// src/class.rs
#[derive(Default)]
pub struct Tourist {
    pub is_ride_subway: bool,
    pub subway_tourist: u32,
}

impl Tourist {

    pub fn counterrider(&self, counter: i32) -> u32 {
        let mut riders = 0u32;
        let mut i = 0;
        while i < counter {
            riders += self.getinsubway(i);
            i += 1;
        }
        riders
    }

    fn getinsubway(&self, _counter: i32) -> u32 {
        1
    }
}

