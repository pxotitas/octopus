//! The tray's chevron, ported from Waybar's tray-arrow.c: it points down
//! while the tray is closed and turns sideways when it opens, on a spring,
//! so it swings a little past and settles.

use std::cell::{Cell, RefCell};
use std::f64::consts::FRAC_PI_2;

use gtk::glib;
use gtk::graphene;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

const STIFFNESS: f64 = 420.0;
const DAMPING: f64 = 17.0;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Arrow {
        pub angle: Cell<f64>,
        pub speed: Cell<f64>,
        pub target: Cell<f64>,
        pub last: Cell<i64>,
        pub tick: RefCell<Option<gtk::TickCallbackId>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Arrow {
        const NAME: &'static str = "OctopusTrayArrow";
        type Type = super::Arrow;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for Arrow {
        fn dispose(&self) {
            if let Some(id) = self.tick.borrow_mut().take() {
                id.remove();
            }
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Arrow {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let Some(child) = widget.first_child() else { return };
            let (w, h) = (widget.width() as f32 / 2.0, widget.height() as f32 / 2.0);
            snapshot.save();
            snapshot.translate(&graphene::Point::new(w, h));
            snapshot.rotate(self.angle.get().to_degrees() as f32);
            snapshot.translate(&graphene::Point::new(-w, -h));
            widget.snapshot_child(&child, snapshot);
            snapshot.restore();
        }
    }
}

glib::wrapper! {
    pub struct Arrow(ObjectSubclass<imp::Arrow>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Arrow {
    pub fn new(child: &impl IsA<gtk::Widget>) -> Self {
        let arrow: Self = glib::Object::new();
        child.set_parent(&arrow);
        arrow
    }

    /// Sideways when open: to the right with the bar on the left, and back.
    pub fn turn(&self, open: bool, right: bool) {
        let imp = self.imp();
        let target = match (open, right) {
            (false, _) => 0.0,
            (true, false) => -FRAC_PI_2,
            (true, true) => FRAC_PI_2,
        };
        if imp.target.get() == target {
            return;
        }
        imp.target.set(target);
        if imp.tick.borrow().is_some() {
            return;
        }
        imp.last.set(0);
        let id = self.add_tick_callback(|arrow, clock| arrow.step(clock.frame_time()));
        *imp.tick.borrow_mut() = Some(id);
    }

    pub fn target_open(&self) -> bool {
        self.imp().target.get() != 0.0
    }

    fn step(&self, now: i64) -> glib::ControlFlow {
        let imp = self.imp();
        let last = imp.last.replace(now);
        let dt = if last == 0 { 0.0 } else { ((now - last) as f64 / 1e6).min(0.05) };
        let (mut angle, mut speed, target) = (imp.angle.get(), imp.speed.get(), imp.target.get());
        for _ in 0..4 {
            let h = dt / 4.0;
            speed += (-STIFFNESS * (angle - target) - DAMPING * speed) * h;
            angle += speed * h;
        }
        self.queue_draw();
        if (angle - target).abs() < 0.001 && speed.abs() < 0.01 {
            imp.angle.set(target);
            imp.speed.set(0.0);
            imp.tick.borrow_mut().take();
            return glib::ControlFlow::Break;
        }
        imp.angle.set(angle);
        imp.speed.set(speed);
        glib::ControlFlow::Continue
    }
}
