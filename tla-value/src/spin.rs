//! A trava dos valores que têm mutabilidade interior, sem a `Mutex` do sistema.
//!
//! O original é uma JVM de uma thread só: os campos de `SetEnumValue`, `RecordValue`,
//! `FcnRcdValue` e dos conjuntos preguiçosos são `private` e mudam no lugar. Aqui o mesmo valor
//! pode ser lido por várias threads de verificação, então cada campo guarda a sua própria trava.
//!
//! `Mutex` do sistema custa caro neste desenho: o `pthread_mutex_t` do macOS ocupa 64 bytes (um
//! `SetEnumValue` crescia de 40 para 96 bytes e a memória residente da verificação subiu 30%) e
//! `lock`/`unlock` são chamadas de biblioteca, sem inlining. O `Mutex` do sistema também custa ~6 ns
//! contra ~2 ns de um par de atômicos em linha, e o caminho quente da verificação toma a trava
//! centenas de vezes por estado.
//!
//! Esta trava é uma bandeira atômica e o dado ao lado dela: um byte de estado e o campo, sem
//! alocação. O laço de espera gira com `spin_loop` e, depois de muitas voltas, cede a thread
//! (`yield_now`), como uma trava de kernel.
//!
//! Uma thread que panicou com a trava na mão não deixa o dado inválido: a bandeira cai no `Drop` do
//! guarda, e o dado é o que a thread que panicou deixou, como o campo do original depois de um
//! `RuntimeException`.

use std::cell::UnsafeCell;
use std::fmt;
use std::hint::spin_loop;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Quantas vezes uma trava já estava tomada (uma aquisição que esperou). Só serve à medição da
/// disputa (`TLARS_LOCK_STATS`): o incremento fica no caminho lento, quando alguém espera.
static CONTENDED: AtomicU64 = AtomicU64::new(0);

/// Se a medição da disputa está ligada (`TLARS_LOCK_STATS`). Desligada, o caminho lento não toca
/// num contador global: cada aquisição disputada virava um RMW na mesma linha de cache de todos os
/// fios (CD-TLARS-128).
fn stats_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TLARS_LOCK_STATS").is_some())
}

/// As aquisições desta trava que encontraram a bandeira acesa.
pub fn contended() -> u64 {
    CONTENDED.load(Ordering::Relaxed)
}

/// Zera o contador da disputa antes de uma medição.
pub fn reset_contended() {
    CONTENDED.store(0, Ordering::Relaxed);
}

/// Um campo mutável com a sua trava: a bandeira e o dado lado a lado.
pub struct Spin<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

/// O dado de um `Spin` só é tocado por quem tem a bandeira, e a bandeira dá a mesma garantia que a
/// trava do sistema: um `Spin<T>` é `Send`/`Sync` quando `T` é `Send`.
unsafe impl<T: Send> Send for Spin<T> {}
unsafe impl<T: Send> Sync for Spin<T> {}

impl<T> Spin<T> {
    /// Um campo com o valor `value`, sem ninguém com a trava.
    pub const fn new(value: T) -> Spin<T> {
        Spin {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(value),
        }
    }

    #[inline]
    pub fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }

    /// Pega a trava: gira enquanto a bandeira estiver acesa por outra thread.
    #[inline]
    pub fn lock(&self) -> SpinGuard<'_, T> {
        let mut spins = 0u32;
        let mut waited = false;
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            if !waited {
                // Uma aquisição que esperou, contada uma vez (a medição da disputa).
                waited = true;
                if stats_on() {
                    CONTENDED.fetch_add(1, Ordering::Relaxed);
                }
            }
            spins += 1;
            if spins < 64 {
                spin_loop();
            } else {
                // A seção crítica é de poucas instruções; se ela demora, a thread que espera cede
                // a CPU em vez de queimá-la.
                std::thread::yield_now();
                spins = 0;
            }
        }
        SpinGuard { spin: self }
    }

    /// Lê o dado **sem** tomar a bandeira (CD-TLARS-108, design D3).
    ///
    /// # Safety
    ///
    /// O chamador garante que o dono do `Spin` já não muda o dado. No `tla-value` isso quer dizer
    /// `is_normalized()` verdadeiro: o único escritor de `values` e `elems` é `normalize` e os
    /// construtores, e `normalize` publica a marca com `Release` depois de escrever. Quem lê a
    /// marca com `Acquire` vê os valores finais, e nenhuma thread volta a escrever neles.
    ///
    /// Chamar isto num objeto que ainda pode mudar é corrida de dados: a escrita não espera
    /// ninguém.
    #[inline]
    pub unsafe fn peek_unlocked(&self) -> &T {
        // SAFETY: contrato do chamador, escrito acima e conferido nos quatro sítios que usam
        // (record, fcn_rcd, set_enum, apply), todos atrás de `is_normalized()`.
        unsafe { &*self.data.get() }
    }
}

impl<T: Default> Default for Spin<T> {
    fn default() -> Spin<T> {
        Spin::new(T::default())
    }
}

impl<T: fmt::Debug> fmt::Debug for Spin<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lock().fmt(out)
    }
}

/// O dado de um `Spin`, com a trava na mão: solta a trava quando cai.
pub struct SpinGuard<'a, T> {
    spin: &'a Spin<T>,
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // A bandeira está com este guarda: ninguém mais toca o dado.
        unsafe { &*self.spin.data.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.spin.data.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.spin.locked.store(false, Ordering::Release);
    }
}

/// Pega a trava do campo. O nome fica curto porque aparece em cada leitura de um valor com estado.
#[inline]
pub fn lock<T>(field: &Spin<T>) -> SpinGuard<'_, T> {
    field.lock()
}
