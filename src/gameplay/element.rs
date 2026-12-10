use bevy::color::LinearRgba;
use bevy::prelude::Reflect;
use rand::prelude::IndexedRandom;
use rand::{Rng, RngExt};

#[derive(Clone, Copy, Debug, Reflect)]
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
            Element::Earth => LinearRgba::rgb(0.8, 0.3, 0.05),
            Element::Fire => LinearRgba::rgb(1.0, 0.2, 0.05),
            Element::Water => LinearRgba::rgb(0.1, 0.3, 1.0),
            Element::Ice => LinearRgba::rgb(0.6, 0.9, 1.0),
            Element::Forest => LinearRgba::rgb(0.3, 0.9, 0.1),
            Element::Lightning => LinearRgba::rgb(1.0, 0.9, 0.1),
        }
    }

    fn random<R: Rng + ?Sized>(&self, rng: &mut R) -> Option<Element> {
        if !rng.random_bool(0.01) {
            None
        } else {
            Element::ALL.choose(rng).copied()
        }
    }
}
