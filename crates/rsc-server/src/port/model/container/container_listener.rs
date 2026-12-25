// Translated from com.openrsc.server.model.container.ContainerListener by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub ContainerListener "com.openrsc.server.model.container.ContainerListener" [] }

impl ContainerListener {
    pub fn fire_item_changed(&self, slot: i32) {
        match self.find::<fn(&Obj, i32)>(CONTAINER_LISTENER_FIRE_ITEM_CHANGED) {
            Some(found) => found(self.obj_ref(), slot),
            None => missing("model.container.ContainerListener.fireItemChanged(int)"),
        }
    }
    pub fn fire_items_changed(&self) {
        match self.find::<fn(&Obj)>(CONTAINER_LISTENER_FIRE_ITEMS_CHANGED) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.container.ContainerListener.fireItemsChanged()"),
        }
    }
    pub fn fire_container_full(&self) {
        match self.find::<fn(&Obj)>(CONTAINER_LISTENER_FIRE_CONTAINER_FULL) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.container.ContainerListener.fireContainerFull()"),
        }
    }
}
