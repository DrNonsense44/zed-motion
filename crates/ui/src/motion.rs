use gpui::{Animation, AnimationExt, AnyElement, App, Div, ElementId, IntoElement, Styled, px};
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum Motion {
    Modal,
    Left,
    Right,
    Bottom,
    Menu,
    Toast,
    Tab,
    Hint,
    Switch(bool),
    Hover,
    Disclosure,
    Row,
    Content,
    Window,
    Scroll,
    Typing,
}

impl Motion {
    pub fn enter(self, element: Div, id: impl Into<ElementId>, cx: &App) -> AnyElement {
        let Some((duration, intensity, x, y)) = self.parameters(cx) else {
            return element.into_any_element();
        };
        element
            .with_animation(id, Animation::new(duration), move |element, progress| {
                let remaining = 1. - segment::spring(progress);
                if progress >= 1. {
                    return element;
                }
                let element = element
                    .relative()
                    .left(px(x * intensity * remaining))
                    .top(px(y * intensity * remaining));
                match self {
                    Self::Switch(_) => element,
                    _ => element.opacity((1. - 0.9 * remaining).clamp(0., 1.)),
                }
            })
            .into_any_element()
    }

    pub fn surface<E: Styled>(
        self,
        element: E,
        id: impl Into<ElementId>,
        window: &mut gpui::Window,
        cx: &mut App,
    ) -> E {
        let Some((_, intensity, _, distance)) = self.parameters(cx) else {
            return element;
        };
        let state = window.use_keyed_state(id, cx, |_, _| Transition::at_rest(false));
        let progress = state.read(cx).value(self, true, window, cx);
        if progress == 1. {
            return element;
        }
        element
            .relative()
            .top(px(distance * intensity * (1. - progress)))
            .opacity(0.45 + 0.55 * progress.clamp(0., 1.))
    }

    pub fn duration(self, cx: &App) -> Option<Duration> {
        self.parameters(cx).map(|p| p.0)
    }

    fn parameters(self, cx: &App) -> Option<(Duration, f32, f32, f32)> {
        let defaults = settings::MotionSettingsContent::default();
        let options = cx
            .try_global::<settings::SettingsStore>()
            .and_then(|store| store.merged_settings().theme.motion.as_ref())
            .unwrap_or(&defaults);
        let (enabled, millis, x, y) = match self {
            Self::Modal => (options.modals, 360., 0., -24.),
            Self::Left => (options.panels, 350., -18., 0.),
            Self::Right => (options.panels, 350., 18., 0.),
            Self::Bottom => (options.panels, 350., 0., 18.),
            Self::Menu => (options.menus, 280., 0., -12.),
            Self::Toast => (options.notifications, 360., 24., 0.),
            Self::Tab => (options.tabs, 310., -14., 0.),
            Self::Content => (options.tabs, 260., 0., 10.),
            Self::Row => (options.lists, 390., 0., 20.),
            Self::Disclosure => (options.lists, 275., 0., 0.),
            Self::Typing => (options.typing, 145., 0., 0.),
            Self::Scroll => (options.scrolling, 165., 0., 0.),
            Self::Window => (options.windows, 320., 0., 8.),
            Self::Hint => (options.tooltips, 165., 0., 6.),
            Self::Hover => (options.interactions, 100., 0., 0.),
            Self::Switch(on) => (options.interactions, 250., if on { -8. } else { 8. }, 0.),
        };
        if cx.reduce_motion() || options.enabled == Some(false) || enabled == Some(false) {
            return None;
        }
        let intensity = match options.preset.as_deref() {
            Some("minimal") => 0.5,
            Some("expressive") => 1.4,
            _ => 1.,
        };
        let duration = millis * intensity / options.speed.unwrap_or(1.).clamp(0.25, 4.);

        Some((Duration::from_millis(duration as u64), intensity, x, y))
    }
}

pub struct Presence {
    transition: Transition,
    last_view: Option<gpui::AnyView>,
}

impl Default for Presence {
    fn default() -> Self {
        Self {
            transition: Transition::at_rest(false),
            last_view: None,
        }
    }
}

impl Presence {
    pub fn frame(
        &mut self,
        motion: Motion,
        current: Option<gpui::AnyView>,
        window: &mut gpui::Window,
        cx: &App,
    ) -> Option<(gpui::AnyView, f32)> {
        if current.is_none() && self.last_view.is_none() {
            return None;
        }
        let visible = current.is_some();
        if let Some(view) = current {
            if self
                .last_view
                .as_ref()
                .is_some_and(|last| last.entity_id() != view.entity_id())
            {
                self.transition = Transition::at_rest(false);
            }
            self.last_view = Some(view);
        }
        let progress = self.transition.value(motion, visible, window, cx);
        if !visible && progress == 0. {
            self.last_view = None;
            return None;
        }
        Some((self.last_view.clone()?, progress))
    }
}

#[derive(Default)]
pub struct RevealBatch(std::cell::Cell<Option<(usize, web_time::Instant)>>);

impl RevealBatch {
    pub fn reset(&self) {
        self.0.set(None);
    }

    pub fn row<E: Styled>(
        &self,
        element: E,
        group: usize,
        index: usize,
        window: &mut gpui::Window,
        cx: &App,
    ) -> E {
        let Some((duration, intensity, _, distance)) = Motion::Row.parameters(cx) else {
            return element;
        };
        let now = web_time::Instant::now();
        let initial = match self.0.get() {
            Some((page, start)) if page == group => start,
            _ => {
                self.0.set(Some((group, now)));
                now
            }
        };
        let opening = initial.elapsed().as_secs_f32() < 0.06;
        let (start, delay) =
            window.with_global_id(("motion-list-row", index).into(), |id, window| {
                window.with_element_state(
                    id,
                    |previous: Option<(usize, web_time::Instant, f32)>, _| {
                        let state = previous
                            .filter(|v| v.0 == group && v.1 >= initial)
                            .unwrap_or_else(|| {
                                (
                                    group,
                                    now,
                                    if opening {
                                        index.min(8) as f32 * 0.05
                                    } else {
                                        0.
                                    },
                                )
                            });
                        ((state.1, state.2), state)
                    },
                )
            });
        if start != initial && !opening && Motion::Scroll.duration(cx).is_none() {
            return element;
        }
        let phase = (start.elapsed().as_secs_f32() / duration.as_secs_f32() - delay).max(0.);
        if phase >= 1. {
            return element;
        }
        window.request_animation_frame();
        element
            .relative()
            .left(px((segment::spring(phase) - 1.) * 30. * intensity))
            .top(px((1. - segment::spring(phase))
                * distance
                * intensity
                * 0.34))
            .opacity(0.1 + 0.9 * (phase * 3.5).min(1.))
    }
}

mod segment;
use segment::Segment;

#[derive(Default)]
pub struct Transition(std::cell::Cell<Option<Segment>>);

impl Transition {
    fn at_rest(open: bool) -> Self {
        let target = if open { 1. } else { 0. };
        Self(std::cell::Cell::new(Some(Segment {
            start: web_time::Instant::now(),
            from: target,
            target,
            seconds: 1.,
        })))
    }

    pub fn value(&self, motion: Motion, open: bool, window: &mut gpui::Window, cx: &App) -> f32 {
        let target = if open { 1. } else { 0. };
        let previous = self.0.get();
        if let Some(segment) = previous
            && segment.target == target
            && segment.from == target
        {
            return target;
        }
        let now = web_time::Instant::now();
        let mut segment = previous.unwrap_or(Segment {
            start: now,
            from: target,
            target,
            seconds: 1.,
        });
        let Some((duration, _, _, _)) = motion.parameters(cx) else {
            self.0.set(Some(Segment {
                start: now,
                from: target,
                target,
                seconds: 1.,
            }));
            return target;
        };
        let value = segment.sample(now);
        if segment.target != target {
            let seconds = duration.as_secs_f32() * if open { 1. } else { 0.8 };
            segment = Segment {
                start: now,
                from: value,
                target,
                seconds: seconds * (value - target).abs().max(0.1),
            };
        }
        if now.duration_since(segment.start).as_secs_f32() < segment.seconds
            && segment.from != target
        {
            window.request_animation_frame();
        } else {
            segment.from = target;
        }
        self.0.set(Some(segment));
        match motion {
            Motion::Hover | Motion::Tab => value.clamp(0., 1.),
            Motion::Left | Motion::Right | Motion::Bottom if value > 1. => 1. + (value - 1.) * 0.19,
            _ => value,
        }
    }
}
