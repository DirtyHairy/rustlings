use std::fmt::Display;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    pub fn extend_to_include(&mut self, other: &Self) {
        let old_x = self.x;
        let old_y = self.y;

        self.x = other.x.min(self.x);
        self.y = other.y.min(self.y);
        self.width =
            ((other.x + other.width as i32).max(old_x + self.width as i32) - self.x) as u32;
        self.height =
            ((other.y + other.height as i32).max(old_y + self.height as i32) - self.y) as u32;
    }

    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let x_left = self.x.max(other.x);
        let x_right = (self.x + self.width as i32).min(other.x + other.width as i32);
        let y_top = self.y.max(other.y);
        let y_bottom = (self.y + self.height as i32).min(other.y + other.height as i32);

        if x_left >= x_right || y_top >= y_bottom {
            None
        } else {
            Some(Rect::new(
                x_left,
                y_top,
                (x_right - x_left) as u32,
                (y_bottom - y_top) as u32,
            ))
        }
    }
}

impl From<&Rect> for sdl3::render::FRect {
    fn from(value: &Rect) -> Self {
        sdl3::render::FRect::new(
            value.x as f32,
            value.y as f32,
            value.width as f32,
            value.height as f32,
        )
    }
}

impl Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}@{},{}", self.width, self.height, self.x, self.y)
    }
}

#[cfg(test)]
mod test {
    use crate::geometry::Rect;

    #[test]
    fn extends_to_top_left() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(3, 2, 5, 5));

        assert_eq!(fixture, Rect::new(3, 2, 7, 8));
    }

    #[test]
    fn extends_to_top_left_no_overlap() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(0, 0, 5, 3));

        assert_eq!(fixture, Rect::new(0, 0, 10, 10));
    }

    #[test]
    fn extends_to_bottom_left() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(7, 8, 5, 5));

        assert_eq!(fixture, Rect::new(5, 5, 7, 8));
    }

    #[test]
    fn extends_to_bottom_left_no_overlap() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(0, 13, 5, 2));

        assert_eq!(fixture, Rect::new(0, 5, 10, 10));
    }

    #[test]
    fn extends_to_top_right() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(8, 3, 5, 5));

        assert_eq!(fixture, Rect::new(5, 3, 8, 7));
    }

    #[test]
    fn extends_to_top_right_no_overlap() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(10, 0, 5, 2));

        assert_eq!(fixture, Rect::new(5, 0, 10, 10));
    }

    #[test]
    fn extends_to_bottom_right() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(8, 7, 5, 5));

        assert_eq!(fixture, Rect::new(5, 5, 8, 7));
    }

    #[test]
    fn extends_to_bottom_right_no_overlap() {
        let mut fixture = Rect::new(5, 5, 5, 5);

        fixture.extend_to_include(&Rect::new(10, 10, 5, 2));

        assert_eq!(fixture, Rect::new(5, 5, 10, 7));
    }

    fn intersect_test(r1: Rect, r2: Rect, result: Option<Rect>) {
        assert_eq!(r1.intersect(&r2), result);
        assert_eq!(r2.intersect(&r1), result);
    }

    #[test]
    fn intersect_disjoint_y() {
        intersect_test(Rect::new(5, 5, 3, 2), Rect::new(6, 11, 4, 8), None);
    }

    #[test]
    fn intersect_disjoint_x() {
        intersect_test(Rect::new(5, 5, 3, 2), Rect::new(10, 6, 6, 8), None);
    }

    #[test]
    fn intersect_top_left() {
        intersect_test(
            Rect::new(5, 6, 7, 8),
            Rect::new(3, 4, 6, 7),
            Some(Rect::new(5, 6, 4, 5)),
        );
    }

    #[test]
    fn intersect_bottom_left() {
        intersect_test(
            Rect::new(5, 6, 7, 8),
            Rect::new(3, 8, 6, 7),
            Some(Rect::new(5, 8, 4, 6)),
        );
    }

    #[test]
    fn intersect_top_right() {
        intersect_test(
            Rect::new(5, 6, 7, 8),
            Rect::new(7, 4, 10, 4),
            Some(Rect::new(7, 6, 5, 2)),
        );
    }

    #[test]
    fn intersect_bottom_right() {
        intersect_test(
            Rect::new(5, 6, 7, 8),
            Rect::new(7, 8, 6, 7),
            Some(Rect::new(7, 8, 5, 6)),
        );
    }

    #[test]
    fn intersect_inclusion() {
        intersect_test(
            Rect::new(5, 6, 7, 8),
            Rect::new(1, 2, 20, 21),
            Some(Rect::new(5, 6, 7, 8)),
        );
    }

    #[test]
    fn intersect_vanishing_width() {
        intersect_test(Rect::new(5, 6, 0, 8), Rect::new(1, 2, 20, 21), None);
    }

    #[test]
    fn intersect_vanishing_height() {
        intersect_test(Rect::new(5, 6, 7, 0), Rect::new(1, 2, 20, 21), None);
    }
}
