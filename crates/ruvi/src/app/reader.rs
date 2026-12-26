//! The connection to the desktop's screen reader. Without the feature
//! `screen-readers` it does nothing, and none of its code is in the app.

#[cfg(feature = "screen-readers")]
mod real {
    use super::super::window::Wake;
    use accesskit::{ActionRequest, TreeUpdate};
    use accesskit_winit::{Adapter, WindowEvent as Asked};
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
    use winit::window::Window;

    pub(crate) use accesskit_winit::Event;

    pub(crate) struct Reader(Adapter);

    impl Reader {
        /// Has to be there before the window is shown.
        pub(crate) fn new(
            event_loop: &ActiveEventLoop,
            window: &Window,
            proxy: EventLoopProxy<Wake>,
        ) -> Self {
            Self(Adapter::with_event_loop_proxy(event_loop, window, proxy))
        }

        /// `tree` is only made if a screen reader runs.
        pub(crate) fn tell(&mut self, tree: impl FnOnce() -> TreeUpdate) {
            self.0.update_if_active(tree);
        }

        pub(crate) fn window_event(&mut self, window: &Window, event: &WindowEvent) {
            self.0.process_event(window, event);
        }
    }

    /// What a screen reader wants: to be told what is on screen, or, with
    /// something in it, that this is done.
    pub(crate) enum Wants {
        Tree,
        Action(ActionRequest),
        Nothing,
    }

    pub(crate) fn wants(event: Event) -> Wants {
        match event.window_event {
            Asked::InitialTreeRequested => Wants::Tree,
            Asked::ActionRequested(ask) => Wants::Action(ask),
            Asked::AccessibilityDeactivated => Wants::Nothing,
        }
    }
}

#[cfg(not(feature = "screen-readers"))]
mod real {
    use super::super::window::Wake;
    use accesskit::{ActionRequest, TreeUpdate};
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
    use winit::window::{Window, WindowId};

    /// There is never one.
    pub(crate) struct Event {
        pub(crate) window_id: WindowId,
        never: std::convert::Infallible,
    }

    pub(crate) struct Reader;

    impl Reader {
        pub(crate) fn new(_: &ActiveEventLoop, _: &Window, _: EventLoopProxy<Wake>) -> Self {
            Self
        }

        pub(crate) fn tell(&mut self, _: impl FnOnce() -> TreeUpdate) {}

        pub(crate) fn window_event(&mut self, _: &Window, _: &WindowEvent) {}
    }

    #[allow(dead_code)]
    pub(crate) enum Wants {
        Tree,
        Action(ActionRequest),
        Nothing,
    }

    pub(crate) fn wants(event: Event) -> Wants {
        match event.never {}
    }
}

pub(crate) use real::{wants, Event, Reader, Wants};
