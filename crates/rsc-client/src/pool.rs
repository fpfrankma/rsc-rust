//! Storage for the scene's models. The original shared them by reference; here they go by id.

use crate::model::Model;
use std::ops::{Index, IndexMut};

/// Stays unique after its model is removed, so an old id can never reach a newer model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModelId {
    pub(crate) slot: usize,
    generation: u32,
}

#[derive(Default)]
struct Slot {
    generation: u32,
    model: Option<Model>,
}

#[derive(Default)]
pub struct Pool {
    slots: Vec<Slot>,
    free: Vec<usize>,
}

impl Pool {
    pub fn insert(&mut self, model: Model) -> ModelId {
        let slot = self.free.pop().unwrap_or_else(|| {
            self.slots.push(Slot::default());
            self.slots.len() - 1
        });
        self.slots[slot].model = Some(model);
        ModelId { slot, generation: self.slots[slot].generation }
    }

    pub fn remove(&mut self, id: ModelId) -> Option<Model> {
        let slot = self.slots.get_mut(id.slot).filter(|slot| slot.generation == id.generation)?;
        let model = slot.model.take()?;
        slot.generation += 1;
        self.free.push(id.slot);
        Some(model)
    }

    pub fn get(&self, id: ModelId) -> Option<&Model> {
        self.slots.get(id.slot).filter(|slot| slot.generation == id.generation)?.model.as_ref()
    }

    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Skips the age check. Only for ids just taken from the scene's own list.
    pub(crate) fn at(&self, slot: usize) -> &Model {
        self.slots[slot].model.as_ref().expect("model is in the pool")
    }

    pub(crate) fn at_mut(&mut self, slot: usize) -> &mut Model {
        self.slots[slot].model.as_mut().expect("model is in the pool")
    }
}

impl Index<ModelId> for Pool {
    type Output = Model;

    fn index(&self, id: ModelId) -> &Model {
        self.get(id).expect("model was removed")
    }
}

impl IndexMut<ModelId> for Pool {
    fn index_mut(&mut self, id: ModelId) -> &mut Model {
        assert_eq!(self.slots[id.slot].generation, id.generation, "model was removed");
        self.at_mut(id.slot)
    }
}
