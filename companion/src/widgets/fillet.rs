//! A concave corner: a square in its CSS `color`, less a quarter disc, so
//! something that meets an edge (or a bar) curves into it instead of
//! meeting it at a right angle. Which corner of the square stays solid says
//! which way it faces.

use std::cell::Cell;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, gsk};

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Fillet {
        pub size: Cell<i32>,
        pub left: Cell<bool>,
        pub top: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Fillet {
        const NAME: &'static str = "OctopusFillet";
        type Type = super::Fillet;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("fillet");
        }
    }

    impl ObjectImpl for Fillet {}

    impl WidgetImpl for Fillet {
        fn measure(&self, _orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            let size = self.size.get();
            (size, size, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let r = self.size.get() as f32;
            if r <= 0.0 {
                return;
            }
            // drawn with the solid corner at the bottom left, then mirrored
            let k = 0.552_285 * r;
            let path = gsk::PathBuilder::new();
            path.move_to(0.0, 0.0);
            path.cubic_to(0.0, k, r - k, r, r, r);
            path.line_to(0.0, r);
            path.close();
            snapshot.save();
            let (sx, sy) = (if self.left.get() { 1.0 } else { -1.0 }, if self.top.get() { -1.0 } else { 1.0 });
            snapshot.translate(&gtk::graphene::Point::new(if sx < 0.0 { r } else { 0.0 }, if sy < 0.0 { r } else { 0.0 }));
            snapshot.scale(sx, sy);
            snapshot.append_fill(&path.to_path(), gsk::FillRule::Winding, &widget.color());
            snapshot.restore();
        }
    }
}

glib::wrapper! {
    pub struct Fillet(ObjectSubclass<imp::Fillet>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Fillet {
    /// `left` and `top` place the solid corner: the one touching both
    /// things it joins.
    pub fn new(size: i32, left: bool, top: bool) -> Self {
        let fillet: Self = glib::Object::new();
        let imp = fillet.imp();
        imp.size.set(size);
        imp.left.set(left);
        imp.top.set(top);
        fillet.set_can_target(false);
        fillet
    }
}
