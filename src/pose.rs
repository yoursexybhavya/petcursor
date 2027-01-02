use crate::math::{mix, wrap_angle, DEG};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AnimalKind {
    Cat = 0,
    Dog = 1,
    Pug = 2,
    Dachshund = 3,
    Hamster = 4,
    Rabbit = 5,
    Tiger = 6,
    Lion = 7,
    Wolf = 8,
    Fox = 9,
    RedPanda = 10,
    Panda = 11,
    Capybara = 12,
    Penguin = 13,
    Duck = 14,
    Frog = 15,
    Axolotl = 16,
    Mouse = 17,
    Spider = 18,
    Crab = 19,
    HermitCrab = 20,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PetCategory {
    Cats = 0,
    Dogs = 1,
    Spiders = 2,
    SmallPets = 3,
    Wild = 4,
}

impl PetCategory {
    pub const ALL: [PetCategory; 5] = [
        PetCategory::Cats,
        PetCategory::Dogs,
        PetCategory::Spiders,
        PetCategory::SmallPets,
        PetCategory::Wild,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            PetCategory::Cats => "Cats",
            PetCategory::Dogs => "Dogs",
            PetCategory::Spiders => "Spiders",
            PetCategory::SmallPets => "Small pets",
            PetCategory::Wild => "Wild",
        }
    }

    pub fn species(self) -> &'static [SpeciesId] {
        match self {
            PetCategory::Cats => &SpeciesId::ALL[0..11],
            PetCategory::Dogs => &SpeciesId::ALL[11..18],
            PetCategory::Spiders => &SpeciesId::ALL[18..21],
            PetCategory::SmallPets => &SpeciesId::ALL[21..24],
            PetCategory::Wild => &SpeciesId::ALL[24..37],
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ColorPreset {
    pub name: &'static str,
    pub hex: u32,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EyePreset {
    pub name: &'static str,
    pub hex: Option<u32>,
}

pub const EYE_PRESETS: [EyePreset; 6] = [
    EyePreset { name: "Original", hex: None },
    EyePreset { name: "Black", hex: Some(0x141414) },
    EyePreset { name: "Gold", hex: Some(0xEAB73C) },
    EyePreset { name: "Blue", hex: Some(0x4FA3E3) },
    EyePreset { name: "Green", hex: Some(0x6FC048) },
    EyePreset { name: "White", hex: Some(0xF6F6F3) },
];

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SpeciesId {
    // Cats (11)
    Shorthair = 0,
    MaineCoon = 1,
    Siamese = 2,
    Persian = 3,
    Sphynx = 4,
    Bengal = 5,
    Ragdoll = 6,
    Munchkin = 7,
    ScottishFold = 8,
    BritishShorthair = 9,
    JapaneseBobtail = 10,
    // Dogs (7)
    BrownDog = 11,
    Pug = 12,
    Dachshund = 13,
    Spitz = 14,
    BorderCollie = 15,
    JackRussell = 16,
    GoldenRetriever = 17,
    // Spiders (3)
    JumpingSpider = 18,
    Tarantula = 19,
    BlackWidowSpider = 20,
    // Small pets (3)
    GoldenHamster = 21,
    GreyMouse = 22,
    GreyRabbit = 23,
    // Wild (13)
    Tiger = 24,
    Lion = 25,
    Wolf = 26,
    Panda = 27,
    Penguin = 28,
    Capybara = 29,
    Axolotl = 30,
    Fox = 31,
    RedPanda = 32,
    Duck = 33,
    Frog = 34,
    Crab = 35,
    HermitCrab = 36,
}

impl SpeciesId {
    pub const ALL: [SpeciesId; 37] = [
        SpeciesId::Shorthair,
        SpeciesId::MaineCoon,
        SpeciesId::Siamese,
        SpeciesId::Persian,
        SpeciesId::Sphynx,
        SpeciesId::Bengal,
        SpeciesId::Ragdoll,
        SpeciesId::Munchkin,
        SpeciesId::ScottishFold,
        SpeciesId::BritishShorthair,
        SpeciesId::JapaneseBobtail,
        SpeciesId::BrownDog,
        SpeciesId::Pug,
        SpeciesId::Dachshund,
        SpeciesId::Spitz,
        SpeciesId::BorderCollie,
        SpeciesId::JackRussell,
        SpeciesId::GoldenRetriever,
        SpeciesId::JumpingSpider,
        SpeciesId::Tarantula,
        SpeciesId::BlackWidowSpider,
        SpeciesId::GoldenHamster,
        SpeciesId::GreyMouse,
        SpeciesId::GreyRabbit,
        SpeciesId::Tiger,
        SpeciesId::Lion,
        SpeciesId::Wolf,
        SpeciesId::Panda,
        SpeciesId::Penguin,
        SpeciesId::Capybara,
        SpeciesId::Axolotl,
        SpeciesId::Fox,
        SpeciesId::RedPanda,
        SpeciesId::Duck,
        SpeciesId::Frog,
        SpeciesId::Crab,
        SpeciesId::HermitCrab,
    ];

    pub const fn from_index(idx: usize) -> Option<Self> {
        if idx < Self::ALL.len() {
            Some(Self::ALL[idx])
        } else {
            None
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            SpeciesId::Shorthair => "shorthair",
            SpeciesId::MaineCoon => "maine_coon",
            SpeciesId::Siamese => "siamese",
            SpeciesId::Persian => "persian",
            SpeciesId::Sphynx => "sphynx",
            SpeciesId::Bengal => "bengal",
            SpeciesId::Ragdoll => "ragdoll",
            SpeciesId::Munchkin => "munchkin",
            SpeciesId::ScottishFold => "scottish_fold",
            SpeciesId::BritishShorthair => "british_shorthair",
            SpeciesId::JapaneseBobtail => "japanese_bobtail",
            SpeciesId::BrownDog => "brown_dog",
            SpeciesId::Pug => "pug",
            SpeciesId::Dachshund => "dachshund",
            SpeciesId::Spitz => "spitz",
            SpeciesId::BorderCollie => "border_collie",
            SpeciesId::JackRussell => "jack_russell",
            SpeciesId::GoldenRetriever => "golden_retriever",
            SpeciesId::JumpingSpider => "jumping_spider",
            SpeciesId::Tarantula => "tarantula",
            SpeciesId::BlackWidowSpider => "black_widow_spider",
            SpeciesId::GoldenHamster => "golden_hamster",
            SpeciesId::GreyMouse => "grey_mouse",
            SpeciesId::GreyRabbit => "grey_rabbit",
            SpeciesId::Tiger => "tiger",
            SpeciesId::Lion => "lion",
            SpeciesId::Wolf => "wolf",
            SpeciesId::Panda => "panda",
            SpeciesId::Penguin => "penguin",
            SpeciesId::Capybara => "capybara",
            SpeciesId::Axolotl => "axolotl",
            SpeciesId::Fox => "fox",
            SpeciesId::RedPanda => "red_panda",
            SpeciesId::Duck => "duck",
            SpeciesId::Frog => "frog",
            SpeciesId::Crab => "crab",
            SpeciesId::HermitCrab => "hermit_crab",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        let k = key.trim().to_ascii_lowercase();
        Self::ALL.iter().copied().find(|s| s.key() == k)
    }

    pub const fn category(self) -> PetCategory {
        match self as u8 {
            0..=10 => PetCategory::Cats,
            11..=17 => PetCategory::Dogs,
            18..=20 => PetCategory::Spiders,
            21..=23 => PetCategory::SmallPets,
            _ => PetCategory::Wild,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            SpeciesId::Shorthair => "Shorthair",
            SpeciesId::MaineCoon => "Maine Coon",
            SpeciesId::Siamese => "Siamese",
            SpeciesId::Persian => "Persian",
            SpeciesId::Sphynx => "Sphynx",
            SpeciesId::Bengal => "Bengal",
            SpeciesId::Ragdoll => "Ragdoll",
            SpeciesId::Munchkin => "Munchkin",
            SpeciesId::ScottishFold => "Scottish Fold",
            SpeciesId::BritishShorthair => "British Shorthair",
            SpeciesId::JapaneseBobtail => "Japanese Bobtail",
            SpeciesId::BrownDog => "Dog",
            SpeciesId::Pug => "Pug",
            SpeciesId::Dachshund => "Dachshund",
            SpeciesId::Spitz => "Spitz",
            SpeciesId::BorderCollie => "Border Collie",
            SpeciesId::JackRussell => "Jack Russell",
            SpeciesId::GoldenRetriever => "Golden retriever",
            SpeciesId::JumpingSpider => "Jumping spider",
            SpeciesId::Tarantula => "Tarantula",
            SpeciesId::BlackWidowSpider => "Black widow spider",
            SpeciesId::GoldenHamster => "Golden hamster",
            SpeciesId::GreyMouse => "Grey mouse",
            SpeciesId::GreyRabbit => "Grey rabbit",
            SpeciesId::Tiger => "Tiger",
            SpeciesId::Lion => "Lion",
            SpeciesId::Wolf => "Wolf",
            SpeciesId::Panda => "Panda",
            SpeciesId::Penguin => "Penguin",
            SpeciesId::Capybara => "Capybara",
            SpeciesId::Axolotl => "Axolotl",
            SpeciesId::Fox => "Fox",
            SpeciesId::RedPanda => "Red panda",
            SpeciesId::Duck => "Duck",
            SpeciesId::Frog => "Frog",
            SpeciesId::Crab => "Crab",
            SpeciesId::HermitCrab => "Hermit crab",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            SpeciesId::BritishShorthair => "British",
            SpeciesId::JapaneseBobtail => "Bobtail",
            SpeciesId::GoldenRetriever => "Golden",
            SpeciesId::JumpingSpider => "Jumping",
            SpeciesId::BlackWidowSpider => "Black widow",
            SpeciesId::GoldenHamster => "Hamster",
            SpeciesId::GreyMouse => "Mouse",
            SpeciesId::GreyRabbit => "Rabbit",
            _ => self.label(),
        }
    }

    pub const fn animal(self) -> AnimalKind {
        match self {
            SpeciesId::Shorthair
            | SpeciesId::MaineCoon
            | SpeciesId::Siamese
            | SpeciesId::Persian
            | SpeciesId::Sphynx
            | SpeciesId::Bengal
            | SpeciesId::Ragdoll
            | SpeciesId::Munchkin
            | SpeciesId::ScottishFold
            | SpeciesId::BritishShorthair
            | SpeciesId::JapaneseBobtail => AnimalKind::Cat,
            SpeciesId::BrownDog
            | SpeciesId::Spitz
            | SpeciesId::BorderCollie
            | SpeciesId::JackRussell
            | SpeciesId::GoldenRetriever => AnimalKind::Dog,
            SpeciesId::Pug => AnimalKind::Pug,
            SpeciesId::Dachshund => AnimalKind::Dachshund,
            SpeciesId::JumpingSpider | SpeciesId::Tarantula | SpeciesId::BlackWidowSpider => AnimalKind::Spider,
            SpeciesId::GoldenHamster => AnimalKind::Hamster,
            SpeciesId::GreyMouse => AnimalKind::Mouse,
            SpeciesId::GreyRabbit => AnimalKind::Rabbit,
            SpeciesId::Tiger => AnimalKind::Tiger,
            SpeciesId::Lion => AnimalKind::Lion,
            SpeciesId::Wolf => AnimalKind::Wolf,
            SpeciesId::Panda => AnimalKind::Panda,
            SpeciesId::Penguin => AnimalKind::Penguin,
            SpeciesId::Capybara => AnimalKind::Capybara,
            SpeciesId::Axolotl => AnimalKind::Axolotl,
            SpeciesId::Fox => AnimalKind::Fox,
            SpeciesId::RedPanda => AnimalKind::RedPanda,
            SpeciesId::Duck => AnimalKind::Duck,
            SpeciesId::Frog => AnimalKind::Frog,
            SpeciesId::Crab => AnimalKind::Crab,
            SpeciesId::HermitCrab => AnimalKind::HermitCrab,
        }
    }

    pub const fn word(self) -> &'static str {
        match self {
            SpeciesId::Shorthair | SpeciesId::BritishShorthair => "MEOW",
            SpeciesId::MaineCoon | SpeciesId::Bengal => "MRROW",
            SpeciesId::Siamese => "YOWL",
            SpeciesId::Persian | SpeciesId::Sphynx | SpeciesId::Ragdoll | SpeciesId::Munchkin | SpeciesId::ScottishFold => "MEW",
            SpeciesId::JapaneseBobtail => "NYAA",
            SpeciesId::BrownDog | SpeciesId::Dachshund | SpeciesId::GoldenRetriever => "WOOF",
            SpeciesId::Pug | SpeciesId::JackRussell => "ARF",
            SpeciesId::Spitz => "YIP",
            SpeciesId::BorderCollie => "BARK",
            SpeciesId::JumpingSpider => "CHIRP",
            SpeciesId::Tarantula => "HISS",
            SpeciesId::BlackWidowSpider => "CLICK",
            SpeciesId::GoldenHamster | SpeciesId::GreyMouse => "SQUEAK",
            SpeciesId::GreyRabbit => "THUMP",
            SpeciesId::Tiger | SpeciesId::Lion => "ROAR",
            SpeciesId::Wolf => "AWOO",
            SpeciesId::Panda => "BLEAT",
            SpeciesId::Penguin => "NOOT",
            SpeciesId::Capybara => "CHIRP",
            SpeciesId::Axolotl => "BLOOP",
            SpeciesId::Fox => "YIP",
            SpeciesId::RedPanda => "HUFF",
            SpeciesId::Duck => "QUACK",
            SpeciesId::Frog => "RIBBIT",
            SpeciesId::Crab | SpeciesId::HermitCrab => "SNIP",
        }
    }

    pub const fn has_pupil(self) -> bool {
        !matches!(
            self,
            SpeciesId::Shorthair
                | SpeciesId::Axolotl
                | SpeciesId::Duck
                | SpeciesId::Frog
                | SpeciesId::JumpingSpider
                | SpeciesId::Tarantula
                | SpeciesId::BlackWidowSpider
                | SpeciesId::Crab
        ) || matches!(self, SpeciesId::ScottishFold | SpeciesId::Bengal | SpeciesId::Ragdoll)
    }

    pub fn coat_presets(self) -> &'static [ColorPreset] {
        static SHORTHAIR: [ColorPreset; 6] = [
            ColorPreset { name: "Black", hex: 0x080809 },
            ColorPreset { name: "Orange", hex: 0xEB8429 },
            ColorPreset { name: "Grey", hex: 0x8A919C },
            ColorPreset { name: "White", hex: 0xF3F2EE },
            ColorPreset { name: "Cream", hex: 0xECD6B4 },
            ColorPreset { name: "Brown", hex: 0x7A543A },
        ];
        static MAINE_COON: [ColorPreset; 3] = [
            ColorPreset { name: "Brown", hex: 0x8D5E38 },
            ColorPreset { name: "Ginger", hex: 0xDA7D33 },
            ColorPreset { name: "Silver", hex: 0x7F8790 },
        ];
        static SIAMESE: [ColorPreset; 3] = [
            ColorPreset { name: "Seal", hex: 0xE6D5BD },
            ColorPreset { name: "Choco", hex: 0xEBE1D3 },
            ColorPreset { name: "Blue", hex: 0xDDE0E5 },
        ];
        static PERSIAN: [ColorPreset; 3] = [
            ColorPreset { name: "White", hex: 0xF3F1ED },
            ColorPreset { name: "Cream", hex: 0xEEDDC2 },
            ColorPreset { name: "Silver", hex: 0xC8CDD3 },
        ];
        static SPHYNX: [ColorPreset; 3] = [
            ColorPreset { name: "Peach", hex: 0xF2C6B6 },
            ColorPreset { name: "Pink", hex: 0xF4BDAA },
            ColorPreset { name: "Slate", hex: 0x736E74 },
        ];
        static BENGAL: [ColorPreset; 3] = [
            ColorPreset { name: "Amber", hex: 0xE1A558 },
            ColorPreset { name: "Snow", hex: 0xEFE6D5 },
            ColorPreset { name: "Charcoal", hex: 0x7E746C },
        ];
        static RAGDOLL: [ColorPreset; 3] = [
            ColorPreset { name: "Seal", hex: 0xF3EDE4 },
            ColorPreset { name: "Blue", hex: 0xEEF0F2 },
            ColorPreset { name: "Lilac", hex: 0xEFE8E8 },
        ];
        static MUNCHKIN: [ColorPreset; 3] = [
            ColorPreset { name: "Tuxedo", hex: 0x16171B },
            ColorPreset { name: "Tabby", hex: 0xD88738 },
            ColorPreset { name: "Cream", hex: 0xEDD7B6 },
        ];
        static FOLD: [ColorPreset; 3] = [
            ColorPreset { name: "Silver", hex: 0x9AA3AD },
            ColorPreset { name: "Cream", hex: 0xE8D2B5 },
            ColorPreset { name: "Ginger", hex: 0xDA9658 },
        ];
        static BRITISH: [ColorPreset; 3] = [
            ColorPreset { name: "Blue", hex: 0x6E7E93 },
            ColorPreset { name: "Cream", hex: 0xE7CFAC },
            ColorPreset { name: "Black", hex: 0x1A1B1E },
        ];
        static BOBTAIL: [ColorPreset; 3] = [
            ColorPreset { name: "Calico", hex: 0xF7F4ED },
            ColorPreset { name: "Ginger", hex: 0xE68532 },
            ColorPreset { name: "Tuxedo", hex: 0x1B1C20 },
        ];
        static BROWN_DOG: [ColorPreset; 3] = [
            ColorPreset { name: "Brown", hex: 0x693714 },
            ColorPreset { name: "Black", hex: 0x1F1E22 },
            ColorPreset { name: "Cream", hex: 0xDFC49C },
        ];
        static PUG: [ColorPreset; 3] = [
            ColorPreset { name: "Fawn", hex: 0xD7BA8B },
            ColorPreset { name: "Black", hex: 0x242327 },
            ColorPreset { name: "Apricot", hex: 0xE4AD6D },
        ];
        static DACHSHUND: [ColorPreset; 3] = [
            ColorPreset { name: "Black & Tan", hex: 0x2C180E },
            ColorPreset { name: "Choco", hex: 0x6B3B22 },
            ColorPreset { name: "Red", hex: 0xB35726 },
        ];
        static SPITZ: [ColorPreset; 3] = [
            ColorPreset { name: "White", hex: 0xF7F5F1 },
            ColorPreset { name: "Orange", hex: 0xE49342 },
            ColorPreset { name: "Cream", hex: 0xEAD8BE },
        ];
        static COLLIE: [ColorPreset; 3] = [
            ColorPreset { name: "Black", hex: 0x1D1F24 },
            ColorPreset { name: "Merle", hex: 0x7A838E },
            ColorPreset { name: "Red", hex: 0x964F29 },
        ];
        static JACK_RUSSELL: [ColorPreset; 3] = [
            ColorPreset { name: "Tan", hex: 0xF9F8F5 },
            ColorPreset { name: "Chestnut", hex: 0xF5F2EC },
            ColorPreset { name: "Lemon", hex: 0xF7F4EB },
        ];
        static RETRIEVER: [ColorPreset; 3] = [
            ColorPreset { name: "Golden", hex: 0xE4AE56 },
            ColorPreset { name: "Cream", hex: 0xEED5A4 },
            ColorPreset { name: "Red", hex: 0xBA7232 },
        ];
        static JUMPING: [ColorPreset; 3] = [
            ColorPreset { name: "Bold", hex: 0x18191E },
            ColorPreset { name: "Regal", hex: 0x33262F },
            ColorPreset { name: "Peacock", hex: 0x234D5D },
        ];
        static TARANTULA: [ColorPreset; 3] = [
            ColorPreset { name: "Redknee", hex: 0x241B18 },
            ColorPreset { name: "Cobalt", hex: 0x2B3D66 },
            ColorPreset { name: "Velvet", hex: 0x2F272B },
        ];
        static WIDOW: [ColorPreset; 3] = [
            ColorPreset { name: "Midnight", hex: 0x101114 },
            ColorPreset { name: "Crimson", hex: 0x1F1518 },
            ColorPreset { name: "Umber", hex: 0x4A332A },
        ];
        static HAMSTER: [ColorPreset; 3] = [
            ColorPreset { name: "Golden", hex: 0xEBA958 },
            ColorPreset { name: "Cream", hex: 0xF0DFC2 },
            ColorPreset { name: "Panda", hex: 0x454346 },
        ];
        static MOUSE: [ColorPreset; 3] = [
            ColorPreset { name: "Grey", hex: 0x878B95 },
            ColorPreset { name: "White", hex: 0xF3F2F0 },
            ColorPreset { name: "Fawn", hex: 0xC99E72 },
        ];
        static RABBIT: [ColorPreset; 3] = [
            ColorPreset { name: "Grey", hex: 0x909AC2 },
            ColorPreset { name: "White", hex: 0xF4F2EE },
            ColorPreset { name: "Cinnamon", hex: 0xC28B61 },
        ];
        static TIGER: [ColorPreset; 3] = [
            ColorPreset { name: "Orange", hex: 0xEE8228 },
            ColorPreset { name: "White", hex: 0xEFECE6 },
            ColorPreset { name: "Golden", hex: 0xE8B974 },
        ];
        static LION: [ColorPreset; 3] = [
            ColorPreset { name: "Tawny", hex: 0xD59746 },
            ColorPreset { name: "White", hex: 0xECE7DE },
            ColorPreset { name: "Amber", hex: 0xC97E32 },
        ];
        static WOLF: [ColorPreset; 3] = [
            ColorPreset { name: "Timber", hex: 0x7A8390 },
            ColorPreset { name: "Arctic", hex: 0xECEEF1 },
            ColorPreset { name: "Shadow", hex: 0x22252A },
        ];
        static PANDA: [ColorPreset; 3] = [
            ColorPreset { name: "Classic", hex: 0xF2F1ED },
            ColorPreset { name: "Warm", hex: 0xF3EAD9 },
            ColorPreset { name: "Smoky", hex: 0xE4E2DC },
        ];
        static PENGUIN: [ColorPreset; 3] = [
            ColorPreset { name: "Emperor", hex: 0x202736 },
            ColorPreset { name: "Little", hex: 0x3E597A },
            ColorPreset { name: "Chinstrap", hex: 0x1C1E24 },
        ];
        static CAPYBARA: [ColorPreset; 3] = [
            ColorPreset { name: "Cocoa", hex: 0x8E5E38 },
            ColorPreset { name: "Caramel", hex: 0xB37C4D },
            ColorPreset { name: "Espresso", hex: 0x5E3D26 },
        ];
        static AXOLOTL: [ColorPreset; 3] = [
            ColorPreset { name: "Rose", hex: 0xF49EB6 },
            ColorPreset { name: "Gold", hex: 0xF2CF68 },
            ColorPreset { name: "Copper", hex: 0xC88A6B },
        ];
        static FOX: [ColorPreset; 3] = [
            ColorPreset { name: "Red", hex: 0xDF6626 },
            ColorPreset { name: "Arctic", hex: 0xF0F1F4 },
            ColorPreset { name: "Silver", hex: 0x5C6069 },
        ];
        static RED_PANDA: [ColorPreset; 3] = [
            ColorPreset { name: "Red", hex: 0xA94322 },
            ColorPreset { name: "Orange", hex: 0xD4682E },
            ColorPreset { name: "Chestnut", hex: 0x7B2F1D },
        ];
        static DUCK: [ColorPreset; 3] = [
            ColorPreset { name: "Duckling", hex: 0xF5C231 },
            ColorPreset { name: "White", hex: 0xF5F4EF },
            ColorPreset { name: "Mallard", hex: 0x2D6D4F },
        ];
        static FROG: [ColorPreset; 3] = [
            ColorPreset { name: "Green", hex: 0x4DB849 },
            ColorPreset { name: "Blue", hex: 0x3F86D8 },
            ColorPreset { name: "Amber", hex: 0xE3A42B },
        ];
        static CRAB: [ColorPreset; 3] = [
            ColorPreset { name: "Coral", hex: 0xE64833 },
            ColorPreset { name: "Blue", hex: 0x3E7AB8 },
            ColorPreset { name: "Gold", hex: 0xE69F2C },
        ];
        static HERMIT: [ColorPreset; 3] = [
            ColorPreset { name: "Coral", hex: 0xE64C36 },
            ColorPreset { name: "Violet", hex: 0x5C6AB8 },
            ColorPreset { name: "Sunset", hex: 0xEE7D2C },
        ];
        match self {
            SpeciesId::Shorthair => &SHORTHAIR,
            SpeciesId::MaineCoon => &MAINE_COON,
            SpeciesId::Siamese => &SIAMESE,
            SpeciesId::Persian => &PERSIAN,
            SpeciesId::Sphynx => &SPHYNX,
            SpeciesId::Bengal => &BENGAL,
            SpeciesId::Ragdoll => &RAGDOLL,
            SpeciesId::Munchkin => &MUNCHKIN,
            SpeciesId::ScottishFold => &FOLD,
            SpeciesId::BritishShorthair => &BRITISH,
            SpeciesId::JapaneseBobtail => &BOBTAIL,
            SpeciesId::BrownDog => &BROWN_DOG,
            SpeciesId::Pug => &PUG,
            SpeciesId::Dachshund => &DACHSHUND,
            SpeciesId::Spitz => &SPITZ,
            SpeciesId::BorderCollie => &COLLIE,
            SpeciesId::JackRussell => &JACK_RUSSELL,
            SpeciesId::GoldenRetriever => &RETRIEVER,
            SpeciesId::JumpingSpider => &JUMPING,
            SpeciesId::Tarantula => &TARANTULA,
            SpeciesId::BlackWidowSpider => &WIDOW,
            SpeciesId::GoldenHamster => &HAMSTER,
            SpeciesId::GreyMouse => &MOUSE,
            SpeciesId::GreyRabbit => &RABBIT,
            SpeciesId::Tiger => &TIGER,
            SpeciesId::Lion => &LION,
            SpeciesId::Wolf => &WOLF,
            SpeciesId::Panda => &PANDA,
            SpeciesId::Penguin => &PENGUIN,
            SpeciesId::Capybara => &CAPYBARA,
            SpeciesId::Axolotl => &AXOLOTL,
            SpeciesId::Fox => &FOX,
            SpeciesId::RedPanda => &RED_PANDA,
            SpeciesId::Duck => &DUCK,
            SpeciesId::Frog => &FROG,
            SpeciesId::Crab => &CRAB,
            SpeciesId::HermitCrab => &HERMIT,
        }
    }

    pub const fn default_eye_hex(self) -> u32 {
        match self {
            SpeciesId::Siamese | SpeciesId::Ragdoll => 0x4EA3E8,
            SpeciesId::ScottishFold | SpeciesId::Munchkin | SpeciesId::Bengal | SpeciesId::Sphynx => 0x76C446,
            SpeciesId::RedPanda
            | SpeciesId::Panda
            | SpeciesId::Fox
            | SpeciesId::JumpingSpider
            | SpeciesId::Tarantula
            | SpeciesId::BlackWidowSpider => 0xF3F2EE,
            SpeciesId::BrownDog
            | SpeciesId::Pug
            | SpeciesId::Dachshund
            | SpeciesId::Spitz
            | SpeciesId::BorderCollie
            | SpeciesId::JackRussell
            | SpeciesId::GoldenRetriever
            | SpeciesId::GoldenHamster
            | SpeciesId::GreyMouse
            | SpeciesId::GreyRabbit
            | SpeciesId::Lion
            | SpeciesId::Penguin
            | SpeciesId::Axolotl
            | SpeciesId::Duck
            | SpeciesId::Frog
            | SpeciesId::Capybara
            | SpeciesId::Crab
            | SpeciesId::HermitCrab => 0x161414,
            _ => 0xEAB73C,
        }
    }

    pub fn pitch_rate(self, preset_idx: u8) -> f32 {
        match self {
            SpeciesId::Shorthair if preset_idx == 1 => 0.88,
            SpeciesId::Shorthair => 1.06,
            SpeciesId::MaineCoon | SpeciesId::BritishShorthair => 0.90,
            SpeciesId::Munchkin | SpeciesId::JapaneseBobtail | SpeciesId::GreyMouse => 1.15,
            SpeciesId::Lion | SpeciesId::Tiger => 0.95,
            _ => 1.0,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PetAppearance {
    pub species: SpeciesId,
    pub coat_preset: u8,
    pub custom_coat_rgb: Option<[u8; 3]>,
    pub eye_preset: u8,
    pub custom_eye_rgb: Option<[u8; 3]>,
    pub shading: bool,
}

impl Default for PetAppearance {
    fn default() -> Self {
        Self::from_species(SpeciesId::Shorthair)
    }
}

#[inline]
pub fn srgb_rgba(hex: u32, a: f32) -> [f32; 4] {
    [
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
        a,
    ]
}

#[inline]
pub fn rgb_u8_to_f4(rgb: [u8; 3], a: f32) -> [f32; 4] {
    [rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0, a]
}

#[inline]
pub fn mix_rgba(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let u = t.clamp(0.0, 1.0);
    [
        mix(a[0], b[0], u),
        mix(a[1], b[1], u),
        mix(a[2], b[2], u),
        mix(a[3], b[3], u),
    ]
}

#[inline]
pub fn hsb_to_rgb(h: f32, s: f32, b: f32) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let s = s.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = b * (1.0 - s);
    let q = b * (1.0 - s * f);
    let t = b * (1.0 - s * (1.0 - f));
    let (r, g, bl) = match i.rem_euclid(6) {
        0 => (b, t, p),
        1 => (q, b, p),
        2 => (p, b, t),
        3 => (p, q, b),
        4 => (t, p, b),
        _ => (b, p, q),
    };
    [
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (bl * 255.0).round() as u8,
    ]
}

#[inline]
pub fn rgb_to_hsb(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let sat = if max <= 1e-6 { 0.0 } else { d / max };
    let hue = if d <= 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() < 1e-6 {
        (((b - r) / d) + 2.0) / 6.0
    } else {
        (((r - g) / d) + 4.0) / 6.0
    };
    (hue, sat, max)
}

#[inline]
pub fn tone_sb_to_rgb(hue: f32, tone: f32) -> [u8; 3] {
    let u = tone.clamp(0.0, 1.0);
    let (sat, bri) = if u < 0.5 {
        (u * 2.0 * 0.92, 0.98)
    } else {
        (0.92, 0.98 - (u - 0.5) * 2.0 * 0.82)
    };
    hsb_to_rgb(hue, sat, bri)
}

#[inline]
pub fn rgb_to_hue_tone(rgb: [u8; 3]) -> (f32, f32) {
    let (h, s, b) = rgb_to_hsb(rgb);
    let tone = if b < 0.96 {
        (0.5 + (0.98 - b) / (2.0 * 0.82)).clamp(0.5, 1.0)
    } else {
        (s / (2.0 * 0.92)).clamp(0.0, 0.5)
    };
    (h, tone)
}

#[inline]
fn parse_hex_rgb(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8])
}

#[derive(Copy, Clone, Debug)]
pub struct CoatColors {
    pub fur: [f32; 4],
    pub rim: [f32; 4],
    pub eye: [f32; 4],
    pub lid: [f32; 4],
    pub pupil: [f32; 4],
    pub accent: [f32; 4],
    pub ear: [f32; 4],
    pub nose: [f32; 4],
    pub mouth: [f32; 4],
    pub tongue: [f32; 4],
    pub mark: [f32; 4],
    pub spin0: [f32; 4],
    pub spin1: [f32; 4],
    pub has_pupil: bool,
    pub has_stripe: bool,
}

impl PetAppearance {
    pub const fn from_species(species: SpeciesId) -> Self {
        Self {
            species,
            coat_preset: 0,
            custom_coat_rgb: None,
            eye_preset: 0,
            custom_eye_rgb: None,
            shading: true,
        }
    }

    #[inline]
    pub const fn animal(self) -> AnimalKind {
        self.species.animal()
    }

    #[inline]
    pub const fn with_shading(mut self, _shading: bool) -> Self {
        self.shading = true;
        self
    }

    pub const fn from_coat(coat: CoatId) -> Self {
        match coat {
            CoatId::BlackCat => Self::from_species(SpeciesId::Shorthair),
            CoatId::OrangeCat => Self {
                species: SpeciesId::Shorthair,
                coat_preset: 1,
                custom_coat_rgb: None,
                eye_preset: 0,
                custom_eye_rgb: None,
                shading: true,
            },
            CoatId::BrownDog => Self::from_species(SpeciesId::BrownDog),
            CoatId::Pug => Self::from_species(SpeciesId::Pug),
            CoatId::Dachshund => Self::from_species(SpeciesId::Dachshund),
            CoatId::GoldenHamster => Self::from_species(SpeciesId::GoldenHamster),
            CoatId::GreyRabbit => Self::from_species(SpeciesId::GreyRabbit),
        }
    }

    pub const fn to_coat_fallback(self) -> CoatId {
        match self.species {
            SpeciesId::Shorthair if self.coat_preset == 1 => CoatId::OrangeCat,
            SpeciesId::BrownDog | SpeciesId::Spitz | SpeciesId::BorderCollie | SpeciesId::JackRussell | SpeciesId::GoldenRetriever => CoatId::BrownDog,
            SpeciesId::Pug => CoatId::Pug,
            SpeciesId::Dachshund => CoatId::Dachshund,
            SpeciesId::GoldenHamster | SpeciesId::GreyMouse => CoatId::GoldenHamster,
            SpeciesId::GreyRabbit => CoatId::GreyRabbit,
            _ => CoatId::BlackCat,
        }
    }

    pub fn from_species_with_defaults(species: SpeciesId) -> Self {
        Self::from_species(species)
    }

    pub fn apply_ini_kv(&mut self, k: &str, v: &str) -> bool {
        match k {
            "coat" => {
                if let Ok(idx) = v.parse::<usize>() {
                    if let Some(&c) = CoatId::ALL.get(idx) {
                        *self = c.to_appearance();
                    }
                }
                true
            }
            "species" => {
                if let Some(sp) = SpeciesId::from_key(v) {
                    self.species = sp;
                    self.coat_preset = 0;
                    self.custom_coat_rgb = None;
                }
                true
            }
            "coat_preset" => {
                if let Ok(idx) = v.parse::<u8>() {
                    let max_p = self.species.coat_presets().len().saturating_sub(1) as u8;
                    self.coat_preset = idx.min(max_p);
                }
                true
            }
            "custom_coat" => {
                self.custom_coat_rgb = if v == "none" { None } else { parse_hex_rgb(v) };
                true
            }
            "eye_preset" => {
                if let Ok(idx) = v.parse::<u8>() {
                    self.eye_preset = idx.min((EYE_PRESETS.len() - 1) as u8);
                }
                true
            }
            "custom_eye" => {
                self.custom_eye_rgb = if v == "none" { None } else { parse_hex_rgb(v) };
                true
            }
            "shading" => {
                self.shading = true;
                true
            }
            _ => false,
        }
    }

    pub fn format_ini(&self) -> String {
        let cc = self
            .custom_coat_rgb
            .map_or_else(|| "none".to_string(), |[r, g, b]| format!("{r:02x}{g:02x}{b:02x}"));
        let ec = self
            .custom_eye_rgb
            .map_or_else(|| "none".to_string(), |[r, g, b]| format!("{r:02x}{g:02x}{b:02x}"));
        format!(
            "coat={}\nspecies={}\ncoat_preset={}\ncustom_coat={}\neye_preset={}\ncustom_eye={}\nshading={}\n",
            self.to_coat_fallback() as usize,
            self.species.key(),
            self.coat_preset,
            cc,
            self.eye_preset,
            ec,
            if self.shading { 1 } else { 0 },
        )
    }

    pub fn coat_rgb(self) -> [u8; 3] {
        if let Some(rgb) = self.custom_coat_rgb {
            return rgb;
        }
        let presets = self.species.coat_presets();
        let idx = (self.coat_preset as usize).min(presets.len().saturating_sub(1));
        let hex = presets[idx].hex;
        [((hex >> 16) & 0xFF) as u8, ((hex >> 8) & 0xFF) as u8, (hex & 0xFF) as u8]
    }

    pub fn eye_rgb(self) -> [u8; 3] {
        if let Some(rgb) = self.custom_eye_rgb {
            return rgb;
        }
        let hex = EYE_PRESETS
            .get(self.eye_preset as usize)
            .and_then(|p| p.hex)
            .unwrap_or_else(|| self.species.default_eye_hex());
        [((hex >> 16) & 0xFF) as u8, ((hex >> 8) & 0xFF) as u8, (hex & 0xFF) as u8]
    }

    pub fn resolve_colors(self) -> CoatColors {
        let presets = self.species.coat_presets();
        let idx = (self.coat_preset as usize).min(presets.len().saturating_sub(1));
        let fur = rgb_u8_to_f4(self.coat_rgb(), 1.0);
        let lum = 0.299 * fur[0] + 0.587 * fur[1] + 0.114 * fur[2];
        let rim = if lum < 0.14 {
            srgb_rgba(0x414141, 1.0)
        } else if lum > 0.72 {
            mix_rgba(fur, srgb_rgba(0xB4AEC0, 1.0), 0.44)
        } else {
            mix_rgba(fur, [1.0, 1.0, 1.0, 1.0], 0.28)
        };
        let eye = rgb_u8_to_f4(self.eye_rgb(), 1.0);
        let is_black_cat = self.species == SpeciesId::Shorthair && self.custom_coat_rgb.is_none() && idx == 0;
        let has_pupil = self.species.has_pupil() || self.eye_preset != 0 || self.custom_eye_rgb.is_some();
        let has_stripe = matches!(
            self.species,
            SpeciesId::Shorthair if (self.coat_preset == 1 && self.custom_coat_rgb.is_none())
        ) || matches!(
            self.species,
            SpeciesId::MaineCoon | SpeciesId::ScottishFold | SpeciesId::Tiger
        );

        let cream = srgb_rgba(0xF6EFE3, 1.0);
        let dark = srgb_rgba(0x1D1917, 1.0);
        let mut accent = if lum < 0.28 {
            mix_rgba(fur, cream, 0.72)
        } else if lum > 0.78 {
            mix_rgba(fur, srgb_rgba(0x7A685C, 1.0), 0.38)
        } else {
            mix_rgba(fur, cream, 0.68)
        };
        let mut ear = mix_rgba(fur, dark, 0.32);
        let mut nose = if lum < 0.16 {
            fur
        } else if matches!(
            self.species,
            SpeciesId::Persian | SpeciesId::Sphynx | SpeciesId::JapaneseBobtail | SpeciesId::GreyMouse | SpeciesId::GreyRabbit | SpeciesId::Tiger | SpeciesId::Axolotl
        ) {
            srgb_rgba(0xDF9094, 1.0)
        } else {
            srgb_rgba(0x1E1A18, 1.0)
        };
        let mut mark = if lum < 0.20 {
            mix_rgba(fur, cream, 0.50)
        } else {
            mix_rgba(fur, dark, 0.66)
        };
        let mouth = srgb_rgba(0x521C18, 1.0);
        let mut tongue = srgb_rgba(0xDF6A6F, 1.0);
        let mut lid = if is_black_cat { eye } else { mix_rgba(fur, dark, 0.56) };

        // Exact curated overrides for iconic species when using preset 0 (or tailored palettes)
        if self.custom_coat_rgb.is_none() {
            match self.species {
                SpeciesId::Shorthair if idx == 0 => {
                    accent = fur;
                    ear = fur;
                    nose = fur;
                    lid = eye;
                    tongue = srgb_rgba(0xD8666C, 1.0);
                }
                SpeciesId::Shorthair if idx == 1 => {
                    accent = srgb_rgba(0x9C4018, 1.0);
                    mark = srgb_rgba(0x9C4018, 1.0);
                    ear = srgb_rgba(0xB85522, 1.0);
                    nose = srgb_rgba(0xD7827B, 1.0);
                }
                SpeciesId::MaineCoon => {
                    mark = srgb_rgba(0x523118, 1.0);
                    ear = srgb_rgba(0x523118, 1.0);
                    accent = srgb_rgba(0xF2E8D5, 1.0);
                }
                SpeciesId::Siamese => {
                    accent = srgb_rgba(0xF4EFE7, 1.0);
                    mark = srgb_rgba(0x4E372B, 1.0);
                    ear = srgb_rgba(0x3E2A1F, 1.0);
                }
                SpeciesId::Ragdoll => {
                    accent = srgb_rgba(0xFAF7F2, 1.0);
                    mark = srgb_rgba(0x5B4133, 1.0);
                    ear = srgb_rgba(0x4B3428, 1.0);
                    nose = srgb_rgba(0xE2999E, 1.0);
                }
                SpeciesId::Persian => {
                    accent = srgb_rgba(0xFAF8F4, 1.0);
                    ear = srgb_rgba(0xE8D9DB, 1.0);
                }
                SpeciesId::Sphynx => {
                    accent = srgb_rgba(0xF7D7CD, 1.0);
                    mark = srgb_rgba(0x8F8A98, 1.0);
                    ear = srgb_rgba(0xEFAEA5, 1.0);
                }
                SpeciesId::Spitz if idx == 0 => {
                    ear = srgb_rgba(0xF4D5D8, 1.0);
                    accent = srgb_rgba(0xFAF9F6, 1.0);
                }
                SpeciesId::Bengal => {
                    accent = srgb_rgba(0xF8F1E4, 1.0);
                    mark = srgb_rgba(0x2F1E12, 1.0);
                    ear = srgb_rgba(0xB87336, 1.0);
                }
                SpeciesId::Munchkin | SpeciesId::BorderCollie | SpeciesId::JapaneseBobtail | SpeciesId::Panda => {
                    accent = srgb_rgba(0xF9F8F5, 1.0);
                    mark = srgb_rgba(0x1D1E22, 1.0);
                    if self.species == SpeciesId::JapaneseBobtail {
                        ear = srgb_rgba(0xE07D2B, 1.0);
                    }
                }
                SpeciesId::GoldenRetriever if idx == 0 => {
                    accent = srgb_rgba(0xF6E4BE, 1.0);
                    ear = srgb_rgba(0xC88A35, 1.0);
                    nose = srgb_rgba(0x181412, 1.0);
                }
                SpeciesId::ScottishFold => {
                    mark = srgb_rgba(0x48525E, 1.0);
                    accent = srgb_rgba(0xEBEEF2, 1.0);
                }
                SpeciesId::BrownDog if idx == 0 => {
                    accent = srgb_rgba(0xDDC6AE, 1.0);
                    ear = srgb_rgba(0x4A2108, 1.0);
                    nose = srgb_rgba(0x181512, 1.0);
                }
                SpeciesId::Pug if idx == 0 => {
                    accent = srgb_rgba(0x281D16, 1.0);
                    ear = srgb_rgba(0x201813, 1.0);
                    nose = srgb_rgba(0x120E0B, 1.0);
                }
                SpeciesId::Dachshund if idx == 0 => {
                    accent = srgb_rgba(0xC68A4A, 1.0);
                    ear = srgb_rgba(0x24120A, 1.0);
                    nose = srgb_rgba(0x15100C, 1.0);
                }
                SpeciesId::JackRussell => {
                    mark = srgb_rgba(0xB8622C, 1.0);
                    ear = srgb_rgba(0xAA5624, 1.0);
                    accent = srgb_rgba(0xF9F8F5, 1.0);
                    nose = srgb_rgba(0x181412, 1.0);
                }
                SpeciesId::Tiger if idx == 0 => {
                    mark = srgb_rgba(0x1B1715, 1.0);
                    accent = srgb_rgba(0xFAF4EA, 1.0);
                    ear = srgb_rgba(0xD8661C, 1.0);
                }
                SpeciesId::Lion => {
                    mark = srgb_rgba(0x884A1E, 1.0);
                    accent = srgb_rgba(0xF6E4C8, 1.0);
                    ear = srgb_rgba(0xE0A04B, 1.0);
                    nose = srgb_rgba(0x5B2E19, 1.0);
                }
                SpeciesId::Wolf => {
                    accent = srgb_rgba(0xF4F6F9, 1.0);
                    mark = srgb_rgba(0x464E59, 1.0);
                }
                SpeciesId::Fox if idx == 0 => {
                    accent = srgb_rgba(0xFAF7F2, 1.0);
                    mark = srgb_rgba(0x261B16, 1.0);
                    ear = srgb_rgba(0x2A1D17, 1.0);
                }
                SpeciesId::RedPanda => {
                    accent = srgb_rgba(0xF7EFE6, 1.0);
                    mark = srgb_rgba(0x361B13, 1.0);
                    ear = srgb_rgba(0xF7EFE6, 1.0);
                }
                SpeciesId::Capybara => {
                    accent = srgb_rgba(0xF3891D, 1.0); // Mandarin orange on head!
                    mark = srgb_rgba(0x4E2E1A, 1.0);   // Dark brown muzzle/ears
                    ear = srgb_rgba(0x52311C, 1.0);
                    tongue = srgb_rgba(0x4BA344, 1.0); // Leaf green on orange!
                }
                SpeciesId::Penguin => {
                    accent = srgb_rgba(0xFBF9F4, 1.0);
                    mark = srgb_rgba(0xF29927, 1.0); // Beak & webbed feet orange
                    ear = srgb_rgba(0xF29927, 1.0);
                }
                SpeciesId::Duck => {
                    accent = srgb_rgba(0xF38922, 1.0); // Orange flat bill & webbed feet
                    mark = srgb_rgba(0xFCE07B, 1.0);
                }
                SpeciesId::Frog => {
                    accent = srgb_rgba(0xCBE99E, 1.0); // Pale lime belly
                    mark = srgb_rgba(0xF7F7F4, 1.0);   // Top eye sclera
                }
                SpeciesId::Axolotl => {
                    accent = srgb_rgba(0xE83D7C, 1.0); // Feathery gill fronds & fin ridge
                    mark = srgb_rgba(0xF9CAD7, 1.0);   // Belly highlight
                }
                SpeciesId::GoldenHamster => {
                    accent = srgb_rgba(0xF7F1E4, 1.0);
                    ear = srgb_rgba(0xD89A72, 1.0);
                    nose = srgb_rgba(0xCC626A, 1.0);
                }
                SpeciesId::GreyMouse => {
                    accent = srgb_rgba(0xEFEAE4, 1.0);
                    ear = srgb_rgba(0xECA4AD, 1.0);
                    nose = srgb_rgba(0xE37C8A, 1.0);
                }
                SpeciesId::GreyRabbit => {
                    accent = srgb_rgba(0xF5F3EE, 1.0);
                    ear = srgb_rgba(0xDDAAB0, 1.0);
                    nose = srgb_rgba(0xCD6B73, 1.0);
                }
                SpeciesId::JumpingSpider => {
                    accent = srgb_rgba(0x28C4B6, 1.0); // Iridescent teal chelicerae
                    mark = srgb_rgba(0xD6DAE2, 1.0);   // Crisp light hair joint bands
                }
                SpeciesId::Tarantula => {
                    accent = srgb_rgba(0xE87722, 1.0); // Flame-orange Redknee femur/patella bands
                    mark = srgb_rgba(0x523E32, 1.0);
                }
                SpeciesId::BlackWidowSpider => {
                    accent = srgb_rgba(0xDF2424, 1.0); // Crimson red hourglass
                    mark = srgb_rgba(0xDF2424, 1.0);
                }
                SpeciesId::Crab => {
                    accent = srgb_rgba(0xF59D7F, 1.0);
                    mark = srgb_rgba(0xB82E1E, 1.0);
                }
                SpeciesId::HermitCrab => {
                    accent = srgb_rgba(0xF2DCC0, 1.0); // Spiral shell base cream
                    mark = srgb_rgba(0xCF783B, 1.0);   // Caramel shell spiral bands
                }
                _ => {}
            }
        } else {
            // Preserve iconic props/accents for non-coat-recolored features when using Custom coat color!
            match self.species {
                SpeciesId::Capybara => {
                    accent = srgb_rgba(0xF3891D, 1.0);
                    tongue = srgb_rgba(0x4BA344, 1.0);
                }
                SpeciesId::Penguin | SpeciesId::Duck => {
                    accent = srgb_rgba(0xF29324, 1.0);
                }
                SpeciesId::BlackWidowSpider => {
                    accent = srgb_rgba(0xDF2424, 1.0);
                }
                SpeciesId::JumpingSpider => {
                    accent = srgb_rgba(0x28C4B6, 1.0);
                }
                SpeciesId::HermitCrab => {
                    accent = srgb_rgba(0xF2DCC0, 1.0);
                }
                _ => {}
            }
        }

        let (spin0, spin1) = if lum < 0.25 {
            (srgb_rgba(0x525252, 1.0), srgb_rgba(0xDADADA, 1.0))
        } else {
            (srgb_rgba(0x9E9E9E, 1.0), srgb_rgba(0x2D2D2D, 1.0))
        };

        CoatColors {
            fur,
            rim,
            eye,
            lid,
            pupil: srgb_rgba(0x111111, 1.0),
            accent,
            ear,
            nose,
            mouth,
            tongue,
            mark,
            spin0,
            spin1,
            has_pupil,
            has_stripe,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CoatId {
    BlackCat = 0,
    OrangeCat = 1,
    BrownDog = 2,
    Pug = 3,
    Dachshund = 4,
    GoldenHamster = 5,
    GreyRabbit = 6,
}

impl CoatId {
    pub const ALL: [CoatId; 7] = [
        CoatId::BlackCat,
        CoatId::OrangeCat,
        CoatId::BrownDog,
        CoatId::Pug,
        CoatId::Dachshund,
        CoatId::GoldenHamster,
        CoatId::GreyRabbit,
    ];

    pub const fn to_appearance(self) -> PetAppearance {
        PetAppearance::from_coat(self)
    }

    pub fn animal(self) -> AnimalKind {
        match self {
            CoatId::BlackCat | CoatId::OrangeCat => AnimalKind::Cat,
            CoatId::BrownDog => AnimalKind::Dog,
            CoatId::Pug => AnimalKind::Pug,
            CoatId::Dachshund => AnimalKind::Dachshund,
            CoatId::GoldenHamster => AnimalKind::Hamster,
            CoatId::GreyRabbit => AnimalKind::Rabbit,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CoatId::BlackCat => "Black cat",
            CoatId::OrangeCat => "Orange striped cat",
            CoatId::BrownDog => "Brown dog",
            CoatId::Pug => "Pug",
            CoatId::Dachshund => "Dachshund",
            CoatId::GoldenHamster => "Golden hamster",
            CoatId::GreyRabbit => "Grey rabbit",
        }
    }

    pub fn word(self) -> &'static str {
        self.to_appearance().species.word()
    }

    pub fn pitch_rate(self) -> f32 {
        match self {
            CoatId::BlackCat => 1.06,
            CoatId::OrangeCat => 0.88,
            _ => 1.0,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct RootPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub pivot_y: f32,
    pub squash: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct SpineJoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub roll: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct HeadPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct EarPose {
    pub pitch: f32,
    pub splay: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct LegPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub curl: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct TailPose {
    pub lift: f32,
    pub side: f32,
    pub curl_up: f32,
    pub curl_side: f32,
    pub wave: f32,
    pub phase: f32,
    pub ground: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct EyePose {
    pub open: f32,
    pub look_x: f32,
    pub look_y: f32,
    pub happy: f32,
    pub dizzy: f32,
    pub phase: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct FxPose {
    pub zzz: f32,
    pub hearts: f32,
    pub stars: f32,
    pub impact_l: f32,
    pub impact_r: f32,
    pub purr: f32,
    pub meow: f32,
    pub loud: f32,
    pub boil: f32,
    pub phase: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct Pose {
    pub root: RootPose,
    pub pelvis: SpineJoint,
    pub chest: SpineJoint,
    pub head: HeadPose,
    pub ear_l: EarPose,
    pub ear_r: EarPose,
    pub leg_fl: LegPose,
    pub leg_fr: LegPose,
    pub leg_bl: LegPose,
    pub leg_br: LegPose,
    pub tail: TailPose,
    pub eyes: EyePose,
    pub mouth_open: f32,
    pub spinner_alpha: f32,
    pub spinner_phase: f32,
    pub shadow_alpha: f32,
    pub shadow_scale: f32,
    pub fx: FxPose,
    /// Optional animal-specific extensions (hamster cheeks/nose, rabbit ear tip fold).
    pub cheek: f32,
    pub nose_wiggle: f32,
    pub ear_tip: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self::rest()
    }
}

impl Pose {
    pub const fn rest() -> Self {
        Self {
            root: RootPose {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                yaw: 0.0,
                pitch: 0.0,
                roll: 0.0,
                pivot_y: 0.0,
                squash: 1.0,
            },
            pelvis: SpineJoint {
                x: 0.0,
                y: 25.0,
                z: -15.0,
                roll: 0.0,
            },
            chest: SpineJoint {
                x: 0.0,
                y: 27.0,
                z: 13.0,
                roll: 0.0,
            },
            head: HeadPose {
                x: 0.0,
                y: 50.0,
                z: 22.0,
                yaw: 0.0,
                pitch: 0.0,
                roll: 0.0,
            },
            ear_l: EarPose {
                pitch: 0.0,
                splay: 0.0,
            },
            ear_r: EarPose {
                pitch: 0.0,
                splay: 0.0,
            },
            leg_fl: LegPose {
                x: 10.0,
                y: 0.0,
                z: 17.0,
                curl: 0.0,
            },
            leg_fr: LegPose {
                x: -10.0,
                y: 0.0,
                z: 17.0,
                curl: 0.0,
            },
            leg_bl: LegPose {
                x: 10.0,
                y: 0.0,
                z: -17.0,
                curl: 0.0,
            },
            leg_br: LegPose {
                x: -10.0,
                y: 0.0,
                z: -17.0,
                curl: 0.0,
            },
            tail: TailPose {
                lift: 35.0 * DEG,
                side: 0.0,
                curl_up: 40.0 * DEG,
                curl_side: 0.0,
                wave: 0.0,
                phase: 0.0,
                ground: 1.0,
            },
            eyes: EyePose {
                open: 1.0,
                look_x: 0.0,
                look_y: 0.0,
                happy: 0.0,
                dizzy: 0.0,
                phase: 0.0,
            },
            mouth_open: 0.0,
            spinner_alpha: 0.0,
            spinner_phase: 0.0,
            shadow_alpha: 1.0,
            shadow_scale: 1.0,
            fx: FxPose {
                zzz: 0.0,
                hearts: 0.0,
                stars: 0.0,
                impact_l: 0.0,
                impact_r: 0.0,
                purr: 0.0,
                meow: 0.0,
                loud: 1.0,
                boil: 0.0,
                phase: 0.0,
            },
            cheek: 0.0,
            nose_wiggle: 0.0,
            ear_tip: 0.0,
        }
    }

    pub fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        let mut out = *a;
        let sa = a.channels();
        let sb = b.channels();
        let mut dst = [0.0f32; N_CHANNELS];
        for i in 0..N_CHANNELS {
            if IS_ANGLE_CH[i] {
                dst[i] = sa[i] + wrap_angle(sb[i] - sa[i]) * t;
            } else {
                dst[i] = mix(sa[i], sb[i], t);
            }
        }
        out.set_channels(&dst);
        out
    }

    pub fn mirror_lr(mut self) -> Self {
        core::mem::swap(&mut self.ear_l, &mut self.ear_r);
        core::mem::swap(&mut self.leg_fl, &mut self.leg_fr);
        core::mem::swap(&mut self.leg_bl, &mut self.leg_br);
        core::mem::swap(&mut self.fx.impact_l, &mut self.fx.impact_r);

        self.root.x = -self.root.x;
        self.root.yaw = -self.root.yaw;
        self.root.roll = -self.root.roll;
        self.pelvis.x = -self.pelvis.x;
        self.pelvis.roll = -self.pelvis.roll;
        self.chest.x = -self.chest.x;
        self.chest.roll = -self.chest.roll;
        self.head.x = -self.head.x;
        self.head.yaw = -self.head.yaw;
        self.head.roll = -self.head.roll;
        self.leg_fl.x = -self.leg_fl.x;
        self.leg_fr.x = -self.leg_fr.x;
        self.leg_bl.x = -self.leg_bl.x;
        self.leg_br.x = -self.leg_br.x;
        self.tail.side = -self.tail.side;
        self.tail.curl_side = -self.tail.curl_side;
        self.eyes.look_x = -self.eyes.look_x;
        self
    }

    #[inline]
    pub fn leg(&self, idx: usize) -> &LegPose {
        match idx {
            0 => &self.leg_fl,
            1 => &self.leg_fr,
            2 => &self.leg_bl,
            _ => &self.leg_br,
        }
    }

    #[inline]
    pub fn leg_mut(&mut self, idx: usize) -> &mut LegPose {
        match idx {
            0 => &mut self.leg_fl,
            1 => &mut self.leg_fr,
            2 => &mut self.leg_bl,
            _ => &mut self.leg_br,
        }
    }

    pub fn channels(&self) -> [f32; N_CHANNELS] {
        [
            self.root.x,
            self.root.y,
            self.root.z,
            self.root.yaw,
            self.root.pitch,
            self.root.roll,
            self.root.pivot_y,
            self.root.squash,
            self.pelvis.x,
            self.pelvis.y,
            self.pelvis.z,
            self.pelvis.roll,
            self.chest.x,
            self.chest.y,
            self.chest.z,
            self.chest.roll,
            self.head.x,
            self.head.y,
            self.head.z,
            self.head.yaw,
            self.head.pitch,
            self.head.roll,
            self.ear_l.pitch,
            self.ear_l.splay,
            self.ear_r.pitch,
            self.ear_r.splay,
            self.leg_fl.x,
            self.leg_fl.y,
            self.leg_fl.z,
            self.leg_fl.curl,
            self.leg_fr.x,
            self.leg_fr.y,
            self.leg_fr.z,
            self.leg_fr.curl,
            self.leg_bl.x,
            self.leg_bl.y,
            self.leg_bl.z,
            self.leg_bl.curl,
            self.leg_br.x,
            self.leg_br.y,
            self.leg_br.z,
            self.leg_br.curl,
            self.tail.lift,
            self.tail.side,
            self.tail.curl_up,
            self.tail.curl_side,
            self.tail.wave,
            self.tail.phase,
            self.tail.ground,
            self.eyes.open,
            self.eyes.look_x,
            self.eyes.look_y,
            self.eyes.happy,
            self.eyes.dizzy,
            self.mouth_open,
            self.shadow_alpha,
            self.shadow_scale,
            self.fx.zzz,
            self.fx.hearts,
            self.fx.stars,
            self.fx.impact_l,
            self.fx.impact_r,
            self.fx.purr,
            self.fx.meow,
            self.fx.loud,
            self.fx.boil,
            self.cheek,
            self.nose_wiggle,
            self.ear_tip,
        ]
    }

    pub fn set_channels(&mut self, c: &[f32; N_CHANNELS]) {
        self.root.x = c[0];
        self.root.y = c[1];
        self.root.z = c[2];
        self.root.yaw = c[3];
        self.root.pitch = c[4];
        self.root.roll = c[5];
        self.root.pivot_y = c[6];
        self.root.squash = c[7];
        self.pelvis.x = c[8];
        self.pelvis.y = c[9];
        self.pelvis.z = c[10];
        self.pelvis.roll = c[11];
        self.chest.x = c[12];
        self.chest.y = c[13];
        self.chest.z = c[14];
        self.chest.roll = c[15];
        self.head.x = c[16];
        self.head.y = c[17];
        self.head.z = c[18];
        self.head.yaw = c[19];
        self.head.pitch = c[20];
        self.head.roll = c[21];
        self.ear_l.pitch = c[22];
        self.ear_l.splay = c[23];
        self.ear_r.pitch = c[24];
        self.ear_r.splay = c[25];
        self.leg_fl.x = c[26];
        self.leg_fl.y = c[27];
        self.leg_fl.z = c[28];
        self.leg_fl.curl = c[29];
        self.leg_fr.x = c[30];
        self.leg_fr.y = c[31];
        self.leg_fr.z = c[32];
        self.leg_fr.curl = c[33];
        self.leg_bl.x = c[34];
        self.leg_bl.y = c[35];
        self.leg_bl.z = c[36];
        self.leg_bl.curl = c[37];
        self.leg_br.x = c[38];
        self.leg_br.y = c[39];
        self.leg_br.z = c[40];
        self.leg_br.curl = c[41];
        self.tail.lift = c[42];
        self.tail.side = c[43];
        self.tail.curl_up = c[44];
        self.tail.curl_side = c[45];
        self.tail.wave = c[46];
        self.tail.phase = c[47];
        self.tail.ground = c[48];
        self.eyes.open = c[49];
        self.eyes.look_x = c[50];
        self.eyes.look_y = c[51];
        self.eyes.happy = c[52];
        self.eyes.dizzy = c[53];
        self.mouth_open = c[54];
        self.shadow_alpha = c[55];
        self.shadow_scale = c[56];
        self.fx.zzz = c[57];
        self.fx.hearts = c[58];
        self.fx.stars = c[59];
        self.fx.impact_l = c[60];
        self.fx.impact_r = c[61];
        self.fx.purr = c[62];
        self.fx.meow = c[63];
        self.fx.loud = c[64];
        self.fx.boil = c[65];
        self.cheek = c[66];
        self.nose_wiggle = c[67];
        self.ear_tip = c[68];
    }
}

pub const N_CHANNELS: usize = 69;
pub const CH_ROOT_YAW: usize = 3;
pub const CH_TAIL_START: usize = 42;
pub const CH_TAIL_END: usize = 49;

/// Angle channels that wrap around [-PI, PI] during transition blending.
pub const IS_ANGLE_CH: [bool; N_CHANNELS] = {
    let mut a = [false; N_CHANNELS];
    a[3] = true; // root.yaw
    a[4] = true; // root.pitch
    a[5] = true; // root.roll
    a[19] = true; // head.yaw
    a[47] = true; // tail.phase
    a
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_37_species_have_valid_palettes_categories_and_legacy_mapping() {
        assert_eq!(SpeciesId::ALL.len(), 37);
        assert_eq!(PetCategory::Cats.species().len(), 11);
        assert_eq!(PetCategory::Dogs.species().len(), 7);
        assert_eq!(PetCategory::Spiders.species().len(), 3);
        assert_eq!(PetCategory::SmallPets.species().len(), 3);
        assert_eq!(PetCategory::Wild.species().len(), 13);

        for (i, &sp) in SpeciesId::ALL.iter().enumerate() {
            assert_eq!(SpeciesId::from_index(i), Some(sp));
            assert_eq!(SpeciesId::from_key(sp.key()), Some(sp));
            assert!(!sp.label().is_empty());
            assert!(!sp.short_label().is_empty());
            let w = sp.word();
            assert!(!w.is_empty() && w.len() <= 6 && w.chars().all(|c| c.is_ascii_uppercase()));
            assert!(!sp.coat_presets().is_empty());

            let mut app = PetAppearance::from_species(sp);
            let cols = app.resolve_colors();
            assert!(cols.fur[3] > 0.9 && cols.eye[3] > 0.9 && cols.mark[3] > 0.9);

            // Custom coat + custom eye color resolves cleanly without degenerate values
            app.custom_coat_rgb = Some([0x3A, 0xA8, 0x9C]);
            app.custom_eye_rgb = Some([0xE5, 0x54, 0x82]);
            let custom = app.resolve_colors();
            assert!((custom.fur[1] - 0xA8 as f32 / 255.0).abs() < 0.01);
            assert!((custom.eye[0] - 0xE5 as f32 / 255.0).abs() < 0.01);
        }

        for &coat in &CoatId::ALL {
            let app = PetAppearance::from_coat(coat);
            assert_eq!(app.species.animal(), coat.animal());
            assert_eq!(app.to_coat_fallback(), coat);
        }
    }
}
