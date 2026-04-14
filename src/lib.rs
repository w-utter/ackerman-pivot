#[derive(Debug)]
pub struct Ackermann<F> {
    width: F,
    length: F,
    max_magnitude: F,

    front_right: F,
    front_left: F,
    back_right: F,
    back_left: F,

    turning_radius: Option<F>,
}

pub trait Float: num::Float {
    const TWO: Self;
    const PI: Self;
    const ZERO: Self;
}

impl Float for f32 {
    const TWO: Self = 2.;
    const ZERO: Self = 0.;
    const PI: Self = std::f32::consts::PI;
}

impl Float for f64 {
    const TWO: Self = 2.;
    const ZERO: Self = 0.;
    const PI: Self = std::f64::consts::PI;
}

impl <F: Float> Ackermann<F> {
    pub fn new(width: F, length: F, max_magnitude: F) -> Self {
        Self {
            width,
            length,
            max_magnitude,
            front_right: F::ZERO,
            front_left: F::ZERO,
            back_right: F::ZERO,
            back_left: F::ZERO,

            turning_radius: None,
        }
    }

    pub fn steer(&mut self, input: F) {
        let normalized = input / self.max_magnitude;

        // otw the recip will go to infinity
        if normalized == F::ZERO {
            self.front_right = F::ZERO;
            self.front_left = F::ZERO;
            self.back_right = F::ZERO;
            self.back_left = F::ZERO;
            self.turning_radius = None;
            return;
        }

        let s = normalized.signum();
        let r = normalized.recip() - s;

        let fl = F::atan((F::TWO * r + self.width) / self.length) - (s * F::PI / F::TWO);
        let fr = F::atan((F::TWO * r - self.width) / self.length) - (s * F::PI / F::TWO);

        let bl = F::atan((F::TWO * r + self.width) / -self.length) + (s * F::PI / F::TWO);
        let br = F::atan((F::TWO * r - self.width) / -self.length) + (s * F::PI / F::TWO);

        self.front_left = fl;
        self.front_right = fr;
        self.back_left = bl;
        self.back_right = br;
        self.turning_radius = Some(r);
    }

    pub fn front_left(&self) -> F {
        self.front_left
    }

    pub fn front_right(&self) -> F {
        self.front_right
    }

    pub fn back_left(&self) -> F {
        self.back_left
    }

    pub fn back_right(&self) -> F {
        self.back_right
    }

    pub fn turning_radius(&self) -> Option<F> {
        self.turning_radius
    }

    pub fn positions(&self) -> (F, F, F, F) {
        (self.front_left, self.front_right, self.back_right, self.back_left)
    }
}

#[test]
fn ackerman() {
    let mut ack = Ackermann::new(2., 4., 1.);

    // spot turning
    {
        ack.steer(1.);
        let (fl, fr, br, bl) = ack.positions();
        let r = ack.turning_radius();

        assert_eq!(fr, -br);
        assert_eq!(fl, -bl);
        assert_eq!(r, Some(0.));

        assert!(f64::abs(fl + 1.10714) < 0.001);
        assert!(f64::abs(fr + 2.03444) < 0.001);

        ack.steer(1.);
        let (fl2, fr2, br2, bl2) = ack.positions();
        let r2 = ack.turning_radius();

        assert_eq!(fr2, -br2);
        assert_eq!(fl2, -bl2);

        assert_eq!(fr2, -br);
        assert_eq!(fl2, -bl);
        assert_eq!(r2, Some(0.));
    }

    // singularity
    {
        ack.steer(0.);
        let (fl, fr, br, bl) = ack.positions();
        let r = ack.turning_radius();
        assert_eq!(fl, 0.);
        assert_eq!(fr, 0.);
        assert_eq!(br, 0.);
        assert_eq!(bl, 0.);
        assert_eq!(r, None);
    }

    // somewhere in between 
    {
        ack.steer(0.5);
        let (fl, fr, br, bl) = ack.positions();
        assert_eq!(fr, -br);
        assert_eq!(fl, -bl);
        assert_eq!(fl, -std::f64::consts::PI / 4.);
        assert_eq!(fr, -std::f64::consts::PI / 2.);
    }
}
