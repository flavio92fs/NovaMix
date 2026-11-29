use crate::{
    app::Message,
    equalizer::{Profile, response},
};
use iced::{
    Color, Point, Rectangle, Renderer, Theme, mouse,
    widget::canvas::{self, Frame, Geometry, Path, Stroke, Text},
};

pub struct Graph<'a> {
    pub profile: &'a Profile,
    pub selected: usize,
    pub channel: usize,
    pub editable: bool,
    pub accent: Color,
}
#[derive(Default)]
pub struct Drag {
    band: Option<usize>,
    channel: usize,
}
fn plot(bounds: Rectangle) -> Rectangle {
    Rectangle {
        x: 36.,
        y: 14.,
        width: (bounds.width - 52.).max(1.),
        height: (bounds.height - 44.).max(1.),
    }
}
fn point(area: Rectangle, hz: i32, gain: f32) -> Point {
    Point::new(
        area.x + ((hz as f32 / 20.).log10() / 3.) * area.width,
        area.y + (12. - gain) / 24. * area.height,
    )
}
impl canvas::Program<Message> for Graph<'_> {
    type State = Drag;
    fn update(
        &self,
        state: &mut Drag,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if state.channel != self.channel || !self.editable {
            state.band = None;
            state.channel = self.channel;
        }
        if !self.editable {
            return None;
        }
        let area = plot(bounds);
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let position = cursor.position_in(bounds)?;
                let band = self
                    .profile
                    .bands
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        position
                            .distance(point(
                                area,
                                a.hz,
                                a.gain as f32 / 10. * self.profile.strength as f32 / 100.,
                            ))
                            .total_cmp(&position.distance(point(
                                area,
                                b.hz,
                                b.gain as f32 / 10. * self.profile.strength as f32 / 100.,
                            )))
                    })?
                    .0;
                let b = self.profile.bands[band];
                if position.distance(point(
                    area,
                    b.hz,
                    b.gain as f32 / 10. * self.profile.strength as f32 / 100.,
                )) <= 14.
                {
                    state.band = Some(band);
                    return Some(canvas::Action::publish(Message::EqBand(band)).and_capture());
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) if state.band.is_some() => {
                let position = cursor.position()?;
                let x = ((position.x - bounds.x - area.x) / area.width).clamp(0., 1.);
                let y = ((position.y - bounds.y - area.y) / area.height).clamp(0., 1.);
                let hz = (20. * 1000f32.powf(x)).round() as i32;
                let gain = ((12. - 24. * y) * 1000. / self.profile.strength.max(1) as f32)
                    .round()
                    .clamp(-120., 120.) as i32;
                return Some(
                    canvas::Action::publish(Message::EqPoint(state.band.unwrap(), hz, gain))
                        .and_capture(),
                );
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if state.band.take().is_some() =>
            {
                return Some(canvas::Action::capture());
            }
            _ => (),
        }
        None
    }
    fn draw(
        &self,
        _: &Drag,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut f = Frame::new(renderer, bounds.size());
        let a = plot(bounds);
        let muted = Color::from_rgb8(142, 157, 163);
        let line = Color::from_rgb8(45, 55, 60);
        for gain in [-12, -6, 0, 6, 12] {
            let y = point(a, 20, gain as f32).y;
            f.stroke(
                &Path::line(Point::new(a.x, y), Point::new(a.x + a.width, y)),
                Stroke::default()
                    .with_color(if gain == 0 { muted } else { line })
                    .with_width(1.),
            );
            f.fill_text(Text {
                content: format!("{gain}"),
                position: Point::new(2., y - 7.),
                color: muted,
                size: 11.into(),
                ..Text::default()
            });
        }
        for (hz, label) in [
            (20, "20"),
            (100, "100"),
            (1000, "1k"),
            (10000, "10k"),
            (20000, "20k Hz"),
        ] {
            let x = point(a, hz, 0.).x;
            f.stroke(
                &Path::line(Point::new(x, a.y), Point::new(x, a.y + a.height)),
                Stroke::default().with_color(line),
            );
            f.fill_text(Text {
                content: label.into(),
                position: Point::new((x - 8.).min(bounds.width - 35.), a.y + a.height + 9.),
                color: muted,
                size: 11.into(),
                ..Text::default()
            });
        }
        let coefficients = self.profile.coefficients();
        let curve = Path::new(|path| {
            for i in 0..=400 {
                let x = i as f32 / 400.;
                let hz = 20. * 1000f64.powf(f64::from(x));
                let gain = response(&coefficients, hz).clamp(-12., 12.) as f32;
                let p = Point::new(a.x + x * a.width, point(a, 20, gain).y);
                if i == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
        });
        let color = if self.profile.enabled != 0 {
            self.accent
        } else {
            muted
        };
        f.stroke(&curve, Stroke::default().with_width(2.).with_color(color));
        for (i, b) in self.profile.bands.iter().enumerate() {
            let p = point(
                a,
                b.hz,
                b.gain as f32 / 10. * self.profile.strength as f32 / 100.,
            );
            f.fill(
                &Path::circle(p, if i == self.selected { 5.5 } else { 3.5 }),
                color,
            );
            if i == self.selected {
                f.stroke(
                    &Path::circle(p, 8.5),
                    Stroke::default().with_color(color).with_width(1.),
                );
            }
        }
        vec![f.into_geometry()]
    }
    fn mouse_interaction(
        &self,
        state: &Drag,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.editable && (state.band.is_some() || cursor.is_over(bounds)) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}
