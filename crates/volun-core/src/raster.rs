use crate::Point;

/// A picture of red, green and blue pixels that lines are drawn on, one color at a time.
///
/// A line is first drawn into a layer of coverage, and the layer is then painted with a color. Two
/// lines that meet in the same layer do not make the joint darker.
pub(crate) struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    coverage: Vec<u8>,
}

impl Canvas {
    /// Creates a white canvas.
    pub(crate) fn new(width: u32, height: u32) -> Self {
        let count = width as usize * height as usize;
        Self {
            width,
            height,
            pixels: vec![255; count * 3],
            coverage: vec![0; count],
        }
    }

    /// Draws a line with round ends into the layer. The pixel `(x, y)` has its center at
    /// `(x + 0.5, y + 0.5)`.
    pub(crate) fn stroke(&mut self, from: Point, to: Point, half_width: f64) {
        let reach = half_width + 1.0;
        let columns = span(
            from.x().min(to.x()) - reach,
            from.x().max(to.x()) + reach,
            self.width,
        );
        let rows = span(
            from.y().min(to.y()) - reach,
            from.y().max(to.y()) + reach,
            self.height,
        );
        for y in rows {
            for x in columns.clone() {
                let center = Point::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
                let covered = to_byte(half_width + 0.5 - distance_to_segment(center, from, to));
                let at = y as usize * self.width as usize + x as usize;
                self.coverage[at] = self.coverage[at].max(covered);
            }
        }
    }

    /// Paints the layer with a color and empties it.
    pub(crate) fn paint(&mut self, rgb: [u8; 3]) {
        let (pixels, _) = self.pixels.as_chunks_mut::<3>();
        for (pixel, covered) in pixels.iter_mut().zip(&mut self.coverage) {
            let weight = u32::from(*covered);
            for (channel, color) in pixel.iter_mut().zip(rgb) {
                let mixed = u32::from(*channel) * (255 - weight) + u32::from(color) * weight;
                *channel = u8::try_from((mixed + 127) / 255).unwrap_or(u8::MAX);
            }
            *covered = 0;
        }
    }

    /// Gives the pixels as red, green and blue bytes, row by row.
    pub(crate) fn into_rgb(self) -> Vec<u8> {
        self.pixels
    }
}

/// The pixels of one side that a line can touch, cut to the canvas. It is empty if there is none.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the values are cut to the size of the canvas first, so they fit in a u32"
)]
fn span(low: f64, high: f64, size: u32) -> std::ops::Range<u32> {
    let last = f64::from(size);
    let start = low.floor().clamp(0.0, last) as u32;
    let end = (high.ceil() + 1.0).clamp(0.0, last) as u32;
    start..end
}

/// How much of a pixel a line covers, from 0 to 255.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is between 0 and 255 after it is cut"
)]
fn to_byte(amount: f64) -> u8 {
    (amount.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn distance_to_segment(at: Point, from: Point, to: Point) -> f64 {
    let (dx, dy) = (to.x() - from.x(), to.y() - from.y());
    let length = dx * dx + dy * dy;
    let along = if length == 0.0 {
        0.0
    } else {
        (((at.x() - from.x()) * dx + (at.y() - from.y()) * dy) / length).clamp(0.0, 1.0)
    };
    let (nearest_x, nearest_y) = (from.x() + along * dx, from.y() + along * dy);
    (at.x() - nearest_x).hypot(at.y() - nearest_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: [u8; 3] = [0, 0, 0];
    const WHITE: [u8; 3] = [255, 255, 255];

    fn point(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    fn pixel(canvas: &Canvas, x: u32, y: u32) -> [u8; 3] {
        let at = (y * canvas.width + x) as usize * 3;
        [
            canvas.pixels[at],
            canvas.pixels[at + 1],
            canvas.pixels[at + 2],
        ]
    }

    fn drawn(width: u32, height: u32, lines: &[(Point, Point)], half_width: f64) -> Canvas {
        let mut canvas = Canvas::new(width, height);
        for (from, to) in lines {
            canvas.stroke(*from, *to, half_width);
        }
        canvas.paint(BLACK);
        canvas
    }

    #[test]
    fn starts_white() {
        let canvas = Canvas::new(3, 2);
        assert!((0..3).all(|x| (0..2).all(|y| pixel(&canvas, x, y) == WHITE)));
        assert_eq!(canvas.into_rgb().len(), 18);
    }

    #[test]
    fn a_line_on_the_centers_of_the_pixels_is_sharp() {
        let canvas = drawn(6, 5, &[(point(1.5, 2.5), point(4.5, 2.5))], 0.5);
        for x in 0..6 {
            let expected = if (1..=4).contains(&x) { BLACK } else { WHITE };
            assert_eq!(pixel(&canvas, x, 2), expected, "x = {x}");
            assert_eq!(pixel(&canvas, x, 1), WHITE, "x = {x}");
            assert_eq!(pixel(&canvas, x, 3), WHITE, "x = {x}");
        }
    }

    #[test]
    fn a_slanted_line_is_smooth_at_its_edges() {
        let canvas = drawn(6, 6, &[(point(0.5, 0.5), point(4.5, 4.5))], 0.5);
        assert_eq!(pixel(&canvas, 2, 2), BLACK);
        assert_eq!(pixel(&canvas, 3, 2), [180; 3]);
        assert_eq!(pixel(&canvas, 2, 3), [180; 3]);
        assert_eq!(pixel(&canvas, 5, 5), WHITE);
        assert_eq!(pixel(&canvas, 0, 5), WHITE);
    }

    #[test]
    fn a_joint_is_not_darker() {
        let whole = drawn(6, 6, &[(point(0.5, 0.5), point(4.5, 4.5))], 0.5);
        let halves = drawn(
            6,
            6,
            &[
                (point(0.5, 0.5), point(2.5, 2.5)),
                (point(2.5, 2.5), point(4.5, 4.5)),
            ],
            0.5,
        );
        assert_eq!(whole.into_rgb(), halves.into_rgb());
    }

    #[test]
    fn a_line_of_one_point_is_a_disk() {
        let center = point(2.5, 2.5);
        let canvas = drawn(5, 5, &[(center, center)], 1.5);
        assert_eq!(pixel(&canvas, 2, 2), BLACK);
        assert_eq!(pixel(&canvas, 2, 1), BLACK);
        assert_eq!(pixel(&canvas, 2, 0), WHITE);
        assert_eq!(pixel(&canvas, 0, 0), WHITE);
    }

    #[test]
    fn paints_with_the_color_and_empties_the_layer() {
        let mut canvas = Canvas::new(3, 3);
        canvas.stroke(point(1.5, 1.5), point(1.5, 1.5), 0.5);
        canvas.paint([65, 105, 225]);
        canvas.paint(BLACK);
        assert_eq!(pixel(&canvas, 1, 1), [65, 105, 225]);
        assert_eq!(pixel(&canvas, 0, 0), WHITE);
    }

    #[test]
    fn a_line_outside_of_the_canvas_changes_nothing() {
        let canvas = drawn(
            4,
            4,
            &[
                (point(-9.0, -9.0), point(-5.0, -5.0)),
                (point(40.0, 40.0), point(90.0, 40.0)),
            ],
            0.5,
        );
        assert_eq!(canvas.into_rgb(), Canvas::new(4, 4).into_rgb());
    }

    #[test]
    fn a_line_that_crosses_the_canvas_is_cut_at_the_edges() {
        let canvas = drawn(4, 3, &[(point(-9.0, 1.5), point(90.0, 1.5))], 0.5);
        assert!((0..4).all(|x| pixel(&canvas, x, 1) == BLACK));
        assert!((0..4).all(|x| pixel(&canvas, x, 0) == WHITE));
    }
}
