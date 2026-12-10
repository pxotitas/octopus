use std::cell::{Cell, Ref, RefCell};
use std::rc::Rc;

use gtk::prelude::*;

/// A widget something hangs on. Callbacks usually hold the widget itself,
/// so it never dies while they live: it counts as gone once it has been on
/// a window and no longer is (its window closed, or it was taken out).
pub struct Owner {
    widget: gtk::glib::WeakRef<gtk::Widget>,
    placed: Cell<bool>,
}

impl Owner {
    pub fn new(widget: &impl IsA<gtk::Widget>) -> Self {
        let widget = widget.upcast_ref::<gtk::Widget>();
        Self {
            placed: Cell::new(widget.root().is_some()),
            widget: widget.downgrade(),
        }
    }

    pub fn gone(&self) -> bool {
        let Some(widget) = self.widget.upgrade() else { return true };
        if widget.root().is_some() {
            self.placed.set(true);
            return false;
        }
        self.placed.get()
    }
}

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

    /// Like `subscribe`, for as long as `owner` is on a window: a widget
    /// rebuilt leaves nothing behind.
    pub fn subscribe_for(&self, owner: &impl IsA<gtk::Widget>, subscriber: impl Fn(&T) + 'static) {
        subscriber(&self.value.borrow());
        let owner = Owner::new(owner);
        self.subscribers.borrow_mut().push(Box::new(move |v| {
            if owner.gone() {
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
