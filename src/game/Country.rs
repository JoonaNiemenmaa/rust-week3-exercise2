pub struct Country {
    nimi: String,
    väestö: i32,
    armeijan_koko: i32,
    valloitetut_maat: Vec<String>,
    is_conquered: bool,
}

impl Country {
    pub fn new(
        nimi: String,
        väestö: i32,
        armeijan_koko: i32,
        valloitetut_maat: Vec<String>,
        is_conquered: bool,
    ) -> Self {
        Country {
            nimi: nimi,
            väestö: väestö,
            armeijan_koko: armeijan_koko,
            valloitetut_maat: valloitetut_maat,
            is_conquered: is_conquered,
        }
    }

    pub fn get_name(&self) -> &String {
        &self.nimi
    }

    pub fn get_population(&self) -> &i32 {
        &self.väestö
    }

    pub fn get_army_size(&self) -> &i32 {
        &self.armeijan_koko
    }

    pub fn print(&self) {
        println!("Name: {}", self.nimi);
        println!("Population: {}", self.väestö);
        println!("Army size: {}", self.armeijan_koko);
    }
}
