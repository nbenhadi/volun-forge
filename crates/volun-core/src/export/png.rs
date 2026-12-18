use crate::export::drawing::{Bounds, ENTRY, EXIT, MARK_RADIUS, PATH, STROKE, WALL};
use crate::export::raster::Canvas;
use crate::{Limits, Maze, Point, Segment, Shape, Solution};

/// The error of drawing a maze as PNG.
///
/// ```
/// use volun_core::{Maze, PngError, SquareGrid};
///
/// let maze = Maze::new(SquareGrid::new(3, 3)?);
/// assert_eq!(maze.to_png(0), Err(PngError::Empty));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PngError {
    /// A cell has no pixels.
    #[error("a cell needs at least one pixel")]
    Empty,
    /// The image has more pixels than the limits allow.
    #[error("the image has too many pixels")]
    TooLarge,
    /// The image could not be written. The text says why.
    #[error("the image could not be written: {0}")]
    Encoding(String),
}

impl<G: Shape> Maze<G> {
    /// Draws the maze as a PNG image and gives the bytes of the file.
    ///
    /// Each cell is `pixels_per_cell` pixels wide. A wall is a tenth of that, and
    /// at least one pixel. The same maze gives the same pixels on every platform.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::{Maze, SquareGrid};
    ///
    /// let maze = Maze::builder(SquareGrid::new(4, 3)?)
    ///     .generator(DepthFirst)
    ///     .seed(7)
    ///     .build()?;
    /// assert!(maze.to_png(10)?.starts_with(b"\x89PNG"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`PngError::Empty`] when `pixels_per_cell` is zero, and
    /// [`PngError::TooLarge`] when the image has more pixels than the default
    /// [`Limits`] allow.
    pub fn to_png(&self, pixels_per_cell: u32) -> Result<Vec<u8>, PngError> {
        self.to_png_with_limits(None, pixels_per_cell, Limits::new())
    }

    /// Draws the maze as a PNG image, with the entry, the exit and the path.
    ///
    /// The entry is green, the exit is red and the path of the solution is a
    /// line.
    ///
    /// The entry and the exit are marked even when the solution has no path.
    ///
    /// # Errors
    ///
    /// The same as [`to_png`](Self::to_png).
    pub fn to_png_with(
        &self,
        solution: &Solution,
        pixels_per_cell: u32,
    ) -> Result<Vec<u8>, PngError> {
        self.to_png_with_limits(Some(solution), pixels_per_cell, Limits::new())
    }

    /// Draws the maze as a PNG image, with the limits that are given.
    ///
    /// Use it when the size comes from a source that can be trusted and a
    /// bigger image is needed on purpose.
    ///
    /// It marks the solution if there is one, as [`to_png_with`](Self::to_png_with) does.
    ///
    /// # Errors
    ///
    /// The same as [`to_png`](Self::to_png), with the pixels that `limits` allow.
    pub fn to_png_with_limits(
        &self,
        solution: Option<&Solution>,
        pixels_per_cell: u32,
        limits: Limits,
    ) -> Result<Vec<u8>, PngError> {
        let border: Vec<Segment> = self.grid().border().collect();
        let layout = Layout::new(&border, pixels_per_cell, limits)?;
        let mut canvas = Canvas::new(layout.width, layout.height);
        for wall in border.iter().copied().chain(self.walls()) {
            canvas.stroke(
                layout.map(wall.start()),
                layout.map(wall.end()),
                layout.half_width,
            );
        }
        canvas.paint(WALL.rgb);
        if let Some(solution) = solution {
            self.mark(&mut canvas, &layout, solution);
        }
        encode(layout.width, layout.height, &canvas.into_rgb())
    }

    fn mark(&self, canvas: &mut Canvas, layout: &Layout, solution: &Solution) {
        let centers: Vec<Point> = solution
            .path()
            .unwrap_or_default()
            .iter()
            .filter_map(|cell| self.grid().center(*cell))
            .map(|center| layout.map(center))
            .collect();
        for pair in centers.windows(2) {
            if let [from, to] = pair {
                canvas.stroke(*from, *to, layout.half_width);
            }
        }
        canvas.paint(PATH.rgb);
        for (cell, color) in [(self.entry(), &ENTRY), (self.exit(), &EXIT)] {
            if let Some(center) = self.grid().center(cell) {
                let at = layout.map(center);
                canvas.stroke(at, at, MARK_RADIUS * layout.scale);
                canvas.paint(color.rgb);
            }
        }
    }
}

// The cells are placed so that a wall falls on the center of its pixels, which keeps it sharp.
struct Layout {
    left: f64,
    top: f64,
    scale: f64,
    margin: f64,
    half_width: f64,
    width: u32,
    height: u32,
}

impl Layout {
    fn new(border: &[Segment], pixels_per_cell: u32, limits: Limits) -> Result<Self, PngError> {
        if pixels_per_cell == 0 {
            return Err(PngError::Empty);
        }
        let bounds = Bounds::of(border);
        let scale = f64::from(pixels_per_cell);
        let half_width = (STROKE * scale).max(1.0) / 2.0;
        let margin = half_width.ceil();
        let size = |from: f64, to: f64| to_count(((to - from) * scale).ceil() + 1.0 + 2.0 * margin);
        let (width, height) = (
            size(bounds.left, bounds.right)?,
            size(bounds.top, bounds.bottom)?,
        );
        if u64::from(width) * u64::from(height) > u64::from(limits.max_pixels()) {
            return Err(PngError::TooLarge);
        }
        Ok(Self {
            left: bounds.left,
            top: bounds.top,
            scale,
            margin,
            half_width,
            width,
            height,
        })
    }

    fn map(&self, point: Point) -> Point {
        Point::new(
            self.margin + 0.5 + (point.x() - self.left) * self.scale,
            self.margin + 0.5 + (point.y() - self.top) * self.scale,
        )
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is checked to be between 0 and the biggest u32 first"
)]
fn to_count(value: f64) -> Result<u32, PngError> {
    if (0.0..=f64::from(u32::MAX)).contains(&value) {
        Ok(value as u32)
    } else {
        Err(PngError::TooLarge)
    }
}

fn encode(width: u32, height: u32, rgb: &[u8]) -> Result<Vec<u8>, PngError> {
    let failed = |error: ::png::EncodingError| PngError::Encoding(error.to_string());
    let mut bytes = Vec::new();
    let mut encoder = ::png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(::png::ColorType::Rgb);
    encoder.set_depth(::png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(failed)?;
    writer.write_image_data(rgb).map_err(failed)?;
    writer.finish().map_err(failed)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use crate::solvers::BreadthFirst;
    use crate::testing::{Ell, id, reference_maze};
    use crate::{Grid, Limits, Maze, PngError, Shape};

    const BLACK: [u8; 3] = [0, 0, 0];
    const WHITE: [u8; 3] = [255, 255, 255];
    const BLUE: [u8; 3] = [65, 105, 225];
    const GREEN: [u8; 3] = [0, 128, 0];
    const RED: [u8; 3] = [255, 0, 0];

    struct Image {
        width: u32,
        height: u32,
        rgb: Vec<u8>,
    }

    impl Image {
        fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
            let at = (y * self.width + x) as usize * 3;
            [self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]]
        }
    }

    fn decode(bytes: &[u8]) -> Result<Image, Box<dyn std::error::Error>> {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info()?;
        let mut rgb = vec![0; reader.output_buffer_size().ok_or("the image is too big")?];
        let info = reader.next_frame(&mut rgb)?;
        assert_eq!(info.color_type, png::ColorType::Rgb);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        Ok(Image {
            width: info.width,
            height: info.height,
            rgb,
        })
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the middle of a wall of the test mazes is a small positive number"
    )]
    fn pixel_of(from: f64, to: f64) -> u32 {
        (1.5 + f64::midpoint(from, to) * 10.0) as u32
    }

    #[test]
    fn the_image_has_a_margin_and_one_pixel_more_than_the_cells()
    -> Result<(), Box<dyn std::error::Error>> {
        let image = decode(&Maze::new(Ell).to_png(10)?)?;
        assert_eq!((image.width, image.height), (23, 23));
        let image = decode(&reference_maze()?.to_png(10)?)?;
        assert_eq!((image.width, image.height), (43, 33));
        Ok(())
    }

    #[test]
    fn draws_the_border_and_the_walls() -> Result<(), Box<dyn std::error::Error>> {
        let image = decode(&Maze::new(Ell).to_png(10)?)?;
        assert_eq!(image.pixel(5, 1), BLACK);
        assert_eq!(image.pixel(11, 5), BLACK);
        assert_eq!(image.pixel(16, 11), BLACK);
        assert_eq!(image.pixel(6, 5), WHITE);
        assert_eq!(image.pixel(6, 16), WHITE);
        Ok(())
    }

    #[test]
    fn a_passage_has_no_wall() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::new(Ell);
        maze.open(id(0), id(1))?;
        let image = decode(&maze.to_png(10)?)?;
        assert_eq!(image.pixel(11, 5), WHITE);
        assert_eq!(image.pixel(16, 11), BLACK);
        Ok(())
    }

    #[test]
    fn has_the_same_walls_as_the_text_drawing() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let image = decode(&maze.to_png(10)?)?;
        for (first, second) in maze.grid().edges() {
            let wall = maze.grid().wall(first, second).ok_or("the cells touch")?;
            let (x, y) = (
                pixel_of(wall.start().x(), wall.end().x()),
                pixel_of(wall.start().y(), wall.end().y()),
            );
            let expected = if maze.is_open(first, second) {
                WHITE
            } else {
                BLACK
            };
            assert_eq!(image.pixel(x, y), expected, "{first:?} and {second:?}");
        }
        Ok(())
    }

    #[test]
    fn draws_the_entry_the_exit_and_the_path() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::new(Ell);
        maze.open(id(0), id(1))?;
        maze.open(id(1), id(2))?;
        let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
        let image = decode(&maze.to_png_with(&solution, 10)?)?;
        assert_eq!(image.pixel(6, 6), GREEN);
        assert_eq!(image.pixel(16, 16), RED);
        assert_eq!(image.pixel(11, 6), BLUE);
        assert_eq!(image.pixel(16, 11), BLUE);
        Ok(())
    }

    #[test]
    fn marks_the_entry_and_the_exit_when_there_is_no_path() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = Maze::new(Ell);
        let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
        let image = decode(&maze.to_png_with(&solution, 10)?)?;
        assert_eq!(image.pixel(6, 6), GREEN);
        assert_eq!(image.pixel(16, 16), RED);
        assert_eq!(image.pixel(9, 6), WHITE);
        Ok(())
    }

    #[test]
    fn gives_the_same_bytes_every_time() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        assert_eq!(maze.to_png(12)?, maze.to_png(12)?);
        Ok(())
    }

    #[test]
    fn a_cell_needs_a_pixel() {
        assert_eq!(Maze::new(Ell).to_png(0), Err(PngError::Empty));
    }

    #[test]
    fn an_image_over_the_limits_is_refused() {
        let maze = Maze::new(Ell);
        let small = Limits::new().with_max_pixels(100);
        assert_eq!(
            maze.to_png_with_limits(None, 10, small),
            Err(PngError::TooLarge)
        );
        assert_eq!(maze.to_png(u32::MAX), Err(PngError::TooLarge));
        assert!(
            maze.to_png_with_limits(None, 10, Limits::new().with_max_pixels(23 * 23))
                .is_ok()
        );
    }
}
