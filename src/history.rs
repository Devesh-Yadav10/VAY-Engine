//! Peg snapshots preserve independent changes to gravity and restitution.
use std::collections::VecDeque;
use vay_engine::Peg;
type Layout = Vec<Peg>;
#[derive(Default)]
pub struct History {
    undo: VecDeque<Layout>,
    redo: Vec<Layout>,
}
impl History {
    pub fn record(&mut self, old: Layout) {
        if self.undo.len() == 64 {
            self.undo.pop_front();
        }
        self.undo.push_back(old);
        self.redo.clear();
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self, current: &mut Layout) {
        if let Some(old) = self.undo.pop_back() {
            self.redo.push(std::mem::replace(current, old));
        }
    }
    pub fn redo(&mut self, current: &mut Layout) {
        if let Some(next) = self.redo.pop() {
            self.undo.push_back(std::mem::replace(current, next));
        }
    }
}
#[test]
fn undo_and_branch() {
    let mut h = History::default();
    let mut pegs = vec![Peg::new(glam::vec2(4., 2.))];
    h.record(vec![]);
    h.undo(&mut pegs);
    assert!(pegs.is_empty());
    h.redo(&mut pegs);
    assert_eq!(pegs, vec![Peg::new(glam::vec2(4., 2.))]);
    h.undo(&mut pegs);
    h.record(pegs);
    assert!(!h.can_redo());
}
#[test]
fn limit() {
    let mut h = History::default();
    for _ in 0..100 {
        h.record(vec![]);
    }
    assert_eq!(h.undo.len(), 64);
}
