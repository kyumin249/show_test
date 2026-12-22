// src/class.rs
#[derive(Default)]
pub struct Tourist {
    pub is_ride_subway: bool,
    pub subway_tourist: u32,
}

impl Tourist {
    pub fn update_subway(&mut self, gi: u32) -> (bool, u32) {
        if self.subway_tourist != gi {
            self.is_ride_subway = true;
            self.subway_tourist = gi;
        }
        (self.is_ride_subway, self.subway_tourist)
    }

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

