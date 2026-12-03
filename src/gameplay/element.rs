use bevy::color::LinearRgba;

#[derive(Clone, Copy, Debug)]
pub enum Element {
    Earth,
    Fire,
    Water,
    Ice,
    Forest,
    Lightning,
}

impl Element {
    pub const ALL: [Element; 6] = [
        Element::Earth,
        Element::Fire,
        Element::Water,
        Element::Ice,
        Element::Forest,
        Element::Lightning,
    ];

    pub fn color(self) -> LinearRgba {
        match self {
            Element::Earth => LinearRgba::rgb(0.45, 0.25, 0.1),
            Element::Fire => LinearRgba::rgb(1.0, 0.2, 0.05),
            Element::Water => LinearRgba::rgb(0.1, 0.3, 1.0),
            Element::Ice => LinearRgba::rgb(0.6, 0.9, 1.0),
            Element::Forest => LinearRgba::rgb(0.1, 0.8, 0.1),
            Element::Lightning => LinearRgba::rgb(1.0, 0.9, 0.1),
        }
    }
}
