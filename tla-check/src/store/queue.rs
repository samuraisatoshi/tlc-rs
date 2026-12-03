//! `StateQueue`: os estados alcançados e ainda não expandidos, na ordem de chegada.

use std::collections::VecDeque;

/// Fila em ordem de chegada (a busca em largura): `enqueue` põe no fim, `dequeue` tira do começo.
/// O jar tem uma fila em disco; o que ela garante, e que a busca usa, é só esta ordem e o tamanho
/// (`size`), que sai como "estados na fila" no fim da busca.
#[derive(Debug)]
pub struct StateQueue<T> {
    items: VecDeque<T>,
}

impl<T> Default for StateQueue<T> {
    fn default() -> Self {
        StateQueue {
            items: VecDeque::new(),
        }
    }
}

impl<T> StateQueue<T> {
    pub fn new() -> StateQueue<T> {
        StateQueue::default()
    }

    /// `sEnqueue` e `enqueue`.
    pub fn enqueue(&mut self, item: T) {
        self.items.push_back(item);
    }

    /// `sDequeue`: o estado mais antigo, ou `None` quando a fila está vazia (o fim da busca).
    pub fn dequeue(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    /// `size`.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// `isEmpty`.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Os itens na ordem da fila, para um ponto de checagem os gravar.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }

    /// Esvazia a fila devolvendo os itens na ordem, para a busca em paralelo tomar posse deles.
    pub fn take_all(&mut self) -> VecDeque<T> {
        std::mem::take(&mut self.items)
    }

    /// A fila de uma lista pronta, na ordem dela.
    pub fn from_items(items: VecDeque<T>) -> StateQueue<T> {
        StateQueue { items }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_come_out_in_the_order_they_arrived() {
        let mut queue = StateQueue::new();
        for item in ["a", "b", "c"] {
            queue.enqueue(item);
        }
        assert_eq!(queue.len(), 3);
        assert_eq!(queue.dequeue(), Some("a"));
        queue.enqueue("d");
        assert_eq!(queue.dequeue(), Some("b"));
        assert_eq!(queue.dequeue(), Some("c"));
        assert_eq!(queue.dequeue(), Some("d"));
        assert!(queue.is_empty());
    }

    #[test]
    fn an_empty_queue_answers_none_and_stays_usable() {
        let mut queue: StateQueue<u8> = StateQueue::new();
        assert_eq!(queue.dequeue(), None);
        assert_eq!(queue.len(), 0);
        queue.enqueue(1);
        assert_eq!(queue.dequeue(), Some(1));
        assert_eq!(queue.dequeue(), None);
    }
}
