//! O alocador global do `tlc-rs`: o contador de memória do limite `--tlcrs-max-memory` (card CD-TLARS-019) e um conjunto de listas livres para objetos pequenos (card CD-TLARS-025). É a segunda peça `unsafe` do projeto (a primeira é a hora local), isolada aqui: a interface `GlobalAlloc` é `unsafe` por definição.
//!
//! A conta só liga quando há limite de memória pedido (`set_metered`): sem limite, o custo é a leitura de um booleano atômico por alocação. "Memória" aqui são os bytes que o programa tem alocados agora, não a memória residente do processo: a diferença (pilhas das threads, fragmentação do alocador, páginas ainda não devolvidas ao sistema) fica documentada no vault.
//!
//! Os objetos de até 256 bytes e alinhamento até 16 saem de listas livres de cada thread, uma por tamanho de 16 em 16 bytes, reabastecidas por blocos de 32 KiB do alocador do sistema que nunca voltam a ele. A avaliação aloca e libera milhões de objetos pequenos por segundo (cada ligação de contexto, cada item de ação, cada valor preguiçoso), e o alocador do sistema custa de 20 a 40 ns por chamada contra poucos ns aqui. Um bloco liberado por outra thread vai para a lista de quem o liberou: os blocos são intercambiáveis. O que sobra ao tamanho ou ao alinhamento vai direto ao sistema.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};

/// O maior objeto que sai das listas livres e o passo entre os tamanhos.
const MAX_SMALL: usize = 256;
const STEP: usize = 16;
const CLASSES: usize = MAX_SMALL / STEP;
/// O tamanho do bloco que reabastece uma lista.
const CHUNK: usize = 32 * 1024;

/// As cabeças das listas livres de uma thread. Sem destrutor e com inicialização constante, para
/// que o acesso seja válido em qualquer momento da vida da thread, inclusive dentro do alocador.
struct Pools {
    heads: [Cell<*mut u8>; CLASSES],
}

thread_local! {
    static POOLS: Pools = const {
        Pools { heads: [const { Cell::new(ptr::null_mut()) }; CLASSES] }
    };
}

/// A classe de tamanho do layout, se ele cabe nas listas livres.
#[inline]
fn class_of(layout: Layout) -> Option<usize> {
    if layout.size() <= MAX_SMALL && layout.align() <= STEP && layout.size() != 0 {
        Some((layout.size() - 1) / STEP)
    } else {
        None
    }
}

/// Tira um bloco da lista da classe, reabastecendo-a se está vazia.
///
/// # Safety
/// `class < CLASSES`.
#[inline]
unsafe fn pool_alloc(class: usize) -> *mut u8 {
    POOLS.with(|pools| {
        let head = pools.heads[class].get();
        if !head.is_null() {
            // SAFETY: todo bloco da lista guarda, nos primeiros bytes, o ponteiro do próximo.
            pools.heads[class].set(unsafe { *(head as *mut *mut u8) });
            return head;
        }
        // SAFETY: `class < CLASSES` e a lista está vazia.
        unsafe { refill(pools, class) }
    })
}

/// Pede um bloco ao sistema, o reparte em objetos da classe e devolve o primeiro.
///
/// # Safety
/// `class < CLASSES` e a lista da classe está vazia.
#[cold]
unsafe fn refill(pools: &Pools, class: usize) -> *mut u8 {
    let size = (class + 1) * STEP;
    let Ok(layout) = Layout::from_size_align(CHUNK, STEP) else {
        return ptr::null_mut();
    };
    // SAFETY: `layout` tem tamanho não nulo.
    let chunk = unsafe { System.alloc(layout) };
    if chunk.is_null() {
        return ptr::null_mut();
    }
    let count = CHUNK / size;
    // O primeiro objeto vai a quem chamou; os outros formam a lista, em ordem de endereço.
    for index in (1..count).rev() {
        // SAFETY: `index * size + size <= CHUNK`, dentro do bloco, e `size >= 16` cabe um ponteiro.
        unsafe {
            let object = chunk.add(index * size);
            *(object as *mut *mut u8) = pools.heads[class].get();
            pools.heads[class].set(object);
        }
    }
    chunk
}

/// Devolve o bloco à lista da classe.
///
/// # Safety
/// `block` veio de `pool_alloc` (ou de outra thread) para a mesma `class`, e não é mais usado.
#[inline]
unsafe fn pool_free(block: *mut u8, class: usize) {
    POOLS.with(|pools| {
        // SAFETY: o bloco tem pelo menos 16 bytes, que cabem o ponteiro.
        unsafe { *(block as *mut *mut u8) = pools.heads[class].get() };
        pools.heads[class].set(block);
    });
}

static METERED: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicIsize = AtomicIsize::new(0);
/// As alocações contadas desde que a conta ligou: serve só para `installed()` saber se este
/// alocador é o do processo.
static COUNTED: AtomicU64 = AtomicU64::new(0);

/// O alocador do sistema com a conta dos bytes vivos.
pub struct Counting;

#[inline]
fn add(bytes: usize) {
    if METERED.load(Ordering::Relaxed) {
        let now = LIVE.fetch_add(bytes as isize, Ordering::Relaxed) + bytes as isize;
        COUNTED.fetch_add(1, Ordering::Relaxed);
        if now > 0 {
            let state = tla_msg::limits::state();
            if let Some(max) = state.max_memory_bytes() {
                if (now as u64) > max {
                    state.trip(tla_msg::limits::Kind::Memory, max, now as u64);
                }
            }
        }
    }
}

#[inline]
fn sub(bytes: usize) {
    if METERED.load(Ordering::Relaxed) {
        LIVE.fetch_sub(bytes as isize, Ordering::Relaxed);
    }
}

// SAFETY: cada método repassa a chamada ao `System` com os mesmos argumentos, e só mexe em
// contadores atômicos antes ou depois; as garantias de `GlobalAlloc` (layout, ponteiro devolvido,
// realocação) são as do alocador do sistema.
unsafe impl GlobalAlloc for Counting {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = match class_of(layout) {
            // SAFETY: `class_of` só devolve classes menores que `CLASSES`.
            Some(class) => unsafe { pool_alloc(class) },
            None => unsafe { System.alloc(layout) },
        };
        if !pointer.is_null() {
            add(layout.size());
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = match class_of(layout) {
            Some(class) => {
                // SAFETY: como em `alloc`; o bloco tem pelo menos `layout.size()` bytes.
                let block = unsafe { pool_alloc(class) };
                if !block.is_null() {
                    unsafe { ptr::write_bytes(block, 0, layout.size()) };
                }
                block
            }
            None => unsafe { System.alloc_zeroed(layout) },
        };
        if !pointer.is_null() {
            add(layout.size());
        }
        pointer
    }

    #[inline]
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        match class_of(layout) {
            // SAFETY: o ponteiro veio de `alloc` com este mesmo layout, logo desta classe.
            Some(class) => unsafe { pool_free(pointer, class) },
            None => unsafe { System.dealloc(pointer, layout) },
        }
        sub(layout.size());
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: `new_size` não é zero e o alinhamento é o do layout antigo, como `realloc` exige.
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let moved = match (class_of(layout), class_of(new_layout)) {
            (None, None) => unsafe { System.realloc(pointer, layout, new_size) },
            (Some(old), Some(new)) if old == new => pointer,
            _ => {
                // Um dos dois lados é pequeno: um bloco novo, a cópia e a liberação do antigo.
                let fresh = unsafe { self.alloc_untracked(new_layout) };
                if !fresh.is_null() {
                    unsafe {
                        ptr::copy_nonoverlapping(pointer, fresh, layout.size().min(new_size));
                        self.dealloc_untracked(pointer, layout);
                    }
                }
                fresh
            }
        };
        if !moved.is_null() {
            sub(layout.size());
            add(new_size);
        }
        moved
    }
}

impl Counting {
    /// `alloc` sem a conta de bytes vivos, para o `realloc`, que a faz por conta própria.
    unsafe fn alloc_untracked(&self, layout: Layout) -> *mut u8 {
        match class_of(layout) {
            Some(class) => unsafe { pool_alloc(class) },
            None => unsafe { System.alloc(layout) },
        }
    }

    /// `dealloc` sem a conta de bytes vivos.
    unsafe fn dealloc_untracked(&self, pointer: *mut u8, layout: Layout) {
        match class_of(layout) {
            Some(class) => unsafe { pool_free(pointer, class) },
            None => unsafe { System.dealloc(pointer, layout) },
        }
    }
}

/// Liga ou desliga a conta. Os bytes alocados antes de ligar não entram, e os que se liberam
/// depois dela podem puxar a soma para baixo de zero: `live_bytes` não devolve negativo.
pub fn set_metered(on: bool) {
    METERED.store(on, Ordering::SeqCst);
}

/// Os bytes que o programa tem alocados, desde que a conta ligou.
pub fn live_bytes() -> u64 {
    LIVE.load(Ordering::Relaxed).max(0) as u64
}

/// Este alocador é o do processo? (O binário `tlc-rs` o instala; um teste da biblioteca, não.)
/// Faz uma alocação de prova com a conta ligada e vê se o contador de alocações andou.
pub fn installed() -> bool {
    let before = COUNTED.load(Ordering::SeqCst);
    let was = METERED.swap(true, Ordering::SeqCst);
    drop(std::hint::black_box(Box::new(0_u64)));
    METERED.store(was, Ordering::SeqCst);
    COUNTED.load(Ordering::SeqCst) != before
}

#[cfg(test)]
mod tests {
    use super::*;

    // Um teste só: a conta e o contador de alocações são globais do processo, e dois testes em
    // paralelo se veriam um ao outro.
    #[test]
    fn the_counter_follows_the_wrapped_allocator_and_a_library_test_is_not_installed() {
        assert!(!installed(), "só o binário instala `Counting` como global");
        let allocator = Counting;
        let layout = Layout::from_size_align(4096, 8).unwrap();
        set_metered(true);
        let before = LIVE.load(Ordering::SeqCst);
        // SAFETY: layout não nulo e válido; o ponteiro devolvido é liberado com o mesmo layout.
        let pointer = unsafe { allocator.alloc(layout) };
        assert!(!pointer.is_null());
        assert_eq!(LIVE.load(Ordering::SeqCst) - before, 4096);
        // SAFETY: `pointer` veio de `alloc` com `layout`; o novo tamanho é não nulo.
        let grown = unsafe { allocator.realloc(pointer, layout, 8192) };
        assert!(!grown.is_null());
        assert_eq!(LIVE.load(Ordering::SeqCst) - before, 8192);
        let grown_layout = Layout::from_size_align(8192, 8).unwrap();
        // SAFETY: `grown` veio de `realloc` com o tamanho de `grown_layout`.
        unsafe { allocator.dealloc(grown, grown_layout) };
        assert_eq!(LIVE.load(Ordering::SeqCst) - before, 0);
        // Os tamanhos pequenos: o bloco zerado vem zerado mesmo depois de reutilizar um sujo, e o
        // `realloc` entre uma classe pequena, outra e um tamanho grande conserva os bytes.
        let small = Layout::from_size_align(40, 8).unwrap();
        // SAFETY: layouts válidos e não nulos; cada ponteiro é liberado com o layout com que foi
        // alocado ou realocado.
        unsafe {
            let dirty = allocator.alloc(small);
            ptr::write_bytes(dirty, 0xAB, 40);
            allocator.dealloc(dirty, small);
            let clean = allocator.alloc_zeroed(small);
            assert_eq!(
                clean, dirty,
                "a lista livre devolve o último bloco liberado"
            );
            assert!((0..40).all(|i| *clean.add(i) == 0));
            for (index, byte) in (0..40_u8).enumerate() {
                *clean.add(index) = byte;
            }
            let bigger = allocator.realloc(clean, small, 200);
            assert!((0..40).all(|i| *bigger.add(i) == i as u8));
            let large = allocator.realloc(bigger, Layout::from_size_align(200, 8).unwrap(), 5000);
            assert!((0..40).all(|i| *large.add(i) == i as u8));
            let back = allocator.realloc(large, Layout::from_size_align(5000, 8).unwrap(), 24);
            assert!((0..24).all(|i| *back.add(i) == i as u8));
            allocator.dealloc(back, Layout::from_size_align(24, 8).unwrap());
        }
        set_metered(false);
        assert!(live_bytes() < (1 << 40));
    }

    #[test]
    fn small_blocks_are_distinct_aligned_and_reused() {
        let allocator = Counting;
        for size in (STEP..=MAX_SMALL).step_by(STEP) {
            let layout = Layout::from_size_align(size, STEP).unwrap();
            // SAFETY: layout válido e não nulo; os blocos se liberam com o mesmo layout.
            unsafe {
                let blocks: Vec<*mut u8> = (0..300)
                    .map(|_| allocator.alloc_untracked(layout))
                    .collect();
                for (index, block) in blocks.iter().enumerate() {
                    assert!(!block.is_null() && block.align_offset(STEP) == 0);
                    ptr::write_bytes(*block, index as u8, size);
                }
                for (index, block) in blocks.iter().enumerate() {
                    assert!(
                        (0..size).all(|i| *block.add(i) == index as u8),
                        "tamanho {size}"
                    );
                }
                let last = *blocks.last().unwrap();
                for block in &blocks {
                    allocator.dealloc_untracked(*block, layout);
                }
                assert_eq!(
                    allocator.alloc_untracked(layout),
                    last,
                    "o último liberado é o primeiro reutilizado"
                );
            }
        }
    }

    #[test]
    fn a_block_freed_by_another_thread_is_reusable_there() {
        let allocator = Counting;
        let layout = Layout::from_size_align(48, 8).unwrap();
        // SAFETY: layout válido e não nulo; o bloco é liberado uma vez, com o mesmo layout.
        let address = unsafe { allocator.alloc_untracked(layout) } as usize;
        let reused = std::thread::spawn(move || {
            let allocator = Counting;
            // SAFETY: o bloco veio de `alloc_untracked` com este layout e ninguém mais o usa.
            unsafe {
                allocator.dealloc_untracked(address as *mut u8, layout);
                allocator.alloc_untracked(layout) as usize
            }
        })
        .join()
        .unwrap();
        assert_eq!(reused, address);
    }
}
