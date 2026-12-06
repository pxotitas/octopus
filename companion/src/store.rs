use std::cell::{Ref, RefCell};
use std::rc::Rc;

use gtk::prelude::*;

/// Callbacks run in registration order; one that answers false is dropped.
type Subscribers<T> = RefCell<Vec<Box<dyn Fn(&T) -> bool>>>;
pub type Listeners<A> = RefCell<Vec<Box<dyn Fn(A)>>>;

/// A value the UI follows: every subscriber runs once on subscribe and again
/// on each change.
pub struct Store<T> {
    value: RefCell<T>,
    subscribers: Subscribers<T>,
}

impl<T: 'static> Store<T> {
    pub fn new(value: T) -> Rc<Self> {
        Rc::new(Self {
            value: RefCell::new(value),
            subscribers: RefCell::new(Vec::new()),
        })
    }

    pub fn get(&self) -> Ref<'_, T> {
        self.value.borrow()
    }

    pub fn set(&self, value: T) {
        *self.value.borrow_mut() = value;
        self.notify();
    }

    pub fn update(&self, change: impl FnOnce(&mut T)) {
        change(&mut self.value.borrow_mut());
        self.notify();
    }

    pub fn subscribe(&self, subscriber: impl Fn(&T) + 'static) {
        subscriber(&self.value.borrow());
        self.subscribers.borrow_mut().push(Box::new(move |v| {
            subscriber(v);
            true
        }));
    }

    /// Like `subscribe`, for as long as `owner` lives: a widget rebuilt
    /// leaves nothing behind.
    pub fn subscribe_for(&self, owner: &impl IsA<gtk::Widget>, subscriber: impl Fn(&T) + 'static) {
        subscriber(&self.value.borrow());
        let owner = owner.upcast_ref::<gtk::Widget>().downgrade();
        self.subscribers.borrow_mut().push(Box::new(move |v| {
            if owner.upgrade().is_none() {
                return false;
            }
            subscriber(v);
            true
        }));
    }

    fn notify(&self) {
        let value = self.value.borrow();
        let mut list = std::mem::take(&mut *self.subscribers.borrow_mut());
        list.retain(|subscriber| subscriber(&value));
        let mut subscribers = self.subscribers.borrow_mut();
        let added = std::mem::take(&mut *subscribers);
        *subscribers = list;
        subscribers.extend(added);
    }
}
