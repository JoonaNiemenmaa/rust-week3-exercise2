use crate::game::Country::Country;

pub struct Player {
    country: Country,
}

impl Player {
    pub fn new(country: Country) -> Self {
        Player { country: country }
    }

    pub fn inspect(&self) {
        println!("An inspection has been completed..");
        println!("Country information:");
        self.country.print();
    }
}
