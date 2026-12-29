use std::fmt;

const STARTING_CASH: i32 = 120_000;
const MAX_INVENTORY: usize = 3;
const DAILY_COSTS: i32 = 1_500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Ios,
    Android,
}

impl fmt::Display for Os {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Os::Ios => write!(f, "iOS"),
            Os::Android => write!(f, "Android"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub name: &'static str,
    pub brand: Brand,
    pub os: Os,
    pub value: i32,
    pub cameras: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Brand {
    Apple,
    Samsung,
    Google,
    Xiaomi,
    OnePlus,
    Motorola,
    Nothing,
}

pub const MODELS: [Model; 65] = [
    Model {
        brand: Brand::Apple,
        name: "iPhone 11",
        os: Os::Ios,
        value: 34_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 13",
        os: Os::Ios,
        value: 57_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 14 Pro",
        os: Os::Ios,
        value: 82_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 7a",
        os: Os::Android,
        value: 32_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy A54",
        os: Os::Android,
        value: 36_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S23",
        os: Os::Android,
        value: 68_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 12",
        os: Os::Ios,
        value: 44_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 15",
        os: Os::Ios,
        value: 91_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 8",
        os: Os::Android,
        value: 63_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S24",
        os: Os::Android,
        value: 96_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone SE 2020",
        os: Os::Ios,
        value: 22_000,
        cameras: 1,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 11 Pro",
        os: Os::Ios,
        value: 42_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 12 Pro",
        os: Os::Ios,
        value: 53_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy A34",
        os: Os::Android,
        value: 28_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy A55",
        os: Os::Android,
        value: 45_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S21",
        os: Os::Android,
        value: 38_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S21 Ultra",
        os: Os::Android,
        value: 57_000,
        cameras: 4,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S22",
        os: Os::Android,
        value: 49_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S22 Ultra",
        os: Os::Android,
        value: 72_000,
        cameras: 4,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S23 Ultra",
        os: Os::Android,
        value: 87_000,
        cameras: 4,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S24 Ultra",
        os: Os::Android,
        value: 112_000,
        cameras: 4,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy S25",
        os: Os::Android,
        value: 99_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 13 Pro",
        os: Os::Ios,
        value: 69_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 14",
        os: Os::Ios,
        value: 67_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 15 Pro",
        os: Os::Ios,
        value: 115_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 16",
        os: Os::Ios,
        value: 118_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 6a",
        os: Os::Android,
        value: 25_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 8a",
        os: Os::Android,
        value: 42_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 9",
        os: Os::Android,
        value: 78_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "Redmi Note 12",
        os: Os::Android,
        value: 19_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "Redmi Note 13 Pro",
        os: Os::Android,
        value: 33_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "POCO X6 Pro",
        os: Os::Android,
        value: 39_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "POCO F6",
        os: Os::Android,
        value: 46_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "Xiaomi 13T",
        os: Os::Android,
        value: 52_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "Xiaomi 14T",
        os: Os::Android,
        value: 72_000,
        cameras: 3,
    },
    Model {
        brand: Brand::OnePlus,
        name: "OnePlus 10T",
        os: Os::Android,
        value: 43_000,
        cameras: 3,
    },
    Model {
        brand: Brand::OnePlus,
        name: "OnePlus 11",
        os: Os::Android,
        value: 65_000,
        cameras: 3,
    },
    Model {
        brand: Brand::OnePlus,
        name: "OnePlus 12R",
        os: Os::Android,
        value: 68_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Motorola,
        name: "Moto G84",
        os: Os::Android,
        value: 26_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Motorola,
        name: "Edge 40 Neo",
        os: Os::Android,
        value: 34_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Motorola,
        name: "Edge 50 Fusion",
        os: Os::Android,
        value: 47_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Nothing,
        name: "Nothing Phone (1)",
        os: Os::Android,
        value: 32_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Nothing,
        name: "Nothing Phone (2a)",
        os: Os::Android,
        value: 38_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Nothing,
        name: "Nothing Phone (2)",
        os: Os::Android,
        value: 54_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 12 mini",
        os: Os::Ios,
        value: 39_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 13 mini",
        os: Os::Ios,
        value: 49_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 13 Pro Max",
        os: Os::Ios,
        value: 77_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 14 Pro Max",
        os: Os::Ios,
        value: 96_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 15 Plus",
        os: Os::Ios,
        value: 96_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 15 Pro Max",
        os: Os::Ios,
        value: 132_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 16 Plus",
        os: Os::Ios,
        value: 133_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 16 Pro",
        os: Os::Ios,
        value: 154_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Apple,
        name: "iPhone 16 Pro Max",
        os: Os::Ios,
        value: 178_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy A15",
        os: Os::Android,
        value: 17_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy A25",
        os: Os::Android,
        value: 23_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy A35",
        os: Os::Android,
        value: 34_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy Z Flip 5",
        os: Os::Android,
        value: 83_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy Z Fold 5",
        os: Os::Android,
        value: 137_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Samsung,
        name: "Galaxy Z Flip 6",
        os: Os::Android,
        value: 105_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 7",
        os: Os::Android,
        value: 48_000,
        cameras: 2,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 7 Pro",
        os: Os::Android,
        value: 61_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 8 Pro",
        os: Os::Android,
        value: 82_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Google,
        name: "Pixel 9 Pro",
        os: Os::Android,
        value: 109_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "Redmi Note 13",
        os: Os::Android,
        value: 24_000,
        cameras: 3,
    },
    Model {
        brand: Brand::Xiaomi,
        name: "POCO X6",
        os: Os::Android,
        value: 31_000,
        cameras: 3,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Battery,
    Screen,
    ChargingPort,
    Camera,
    Speaker,
    FaceId,
}

impl Fault {
    pub fn name(self) -> &'static str {
        match self {
            Fault::Battery => "изношен аккумулятор",
            Fault::Screen => "разбит экран",
            Fault::ChargingPort => "неисправен разъём",
            Fault::Camera => "не работает камера",
            Fault::Speaker => "хрипит динамик",
            Fault::FaceId => "не работает Face ID",
        }
    }

    pub fn repair_cost(self) -> i32 {
        match self {
            Fault::Battery => 3_500,
            Fault::Screen => 8_000,
            Fault::ChargingPort => 2_500,
            Fault::Camera => 5_500,
            Fault::Speaker => 2_000,
            Fault::FaceId => 9_000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Excellent,
    Good,
    Worn,
    Damaged,
}

impl Condition {
    pub fn name(self) -> &'static str {
        match self {
            Condition::Excellent => "Отличное",
            Condition::Good => "Хорошее",
            Condition::Worn => "Потёртый корпус",
            Condition::Damaged => "Следы сильного износа",
        }
    }

    fn value_factor(self) -> f32 {
        match self {
            Condition::Excellent => 1.0,
            Condition::Good => 0.90,
            Condition::Worn => 0.78,
            Condition::Damaged => 0.63,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub model: usize,
    pub condition: Condition,
    pub faults: Vec<Fault>,
    pub battery_health: u8,
    pub storage_gb: u16,
    pub price: i32,
    pub inspected: bool,
    pub bargaining_attempts: u8,
    pub seller_patience: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairQuality {
    Aftermarket,
    Original,
}

impl RepairQuality {
    pub fn name(self) -> &'static str {
        match self {
            RepairQuality::Aftermarket => "Аналоги",
            RepairQuality::Original => "Оригинал",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarketFilter {
    #[default]
    All,
    Ios,
    Android,
}

impl MarketFilter {
    pub fn matches(self, model: Model) -> bool {
        match self {
            MarketFilter::All => true,
            MarketFilter::Ios => model.os == Os::Ios,
            MarketFilter::Android => model.os == Os::Android,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Phone {
    pub model: usize,
    pub condition: Condition,
    pub faults: Vec<Fault>,
    pub battery_health: u8,
    pub storage_gb: u16,
    pub modified: bool,
    pub repair_quality: Option<RepairQuality>,
    pub inspected: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Market,
    Workshop,
}

pub struct Game {
    pub cash: i32,
    pub day: u32,
    pub reputation: i32,
    pub tab: Tab,
    pub market: Vec<Offer>,
    pub inventory: Vec<Phone>,
    pub market_filter: MarketFilter,
    pub market_page: usize,
    pub repair_quality: RepairQuality,
    pub notice: String,
    pub market_trend: i8,
    pub trend_message: String,
    random_state: u32,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Self {
            cash: STARTING_CASH,
            day: 1,
            reputation: 50,
            tab: Tab::Market,
            market: Vec::new(),
            inventory: Vec::new(),
            market_filter: MarketFilter::All,
            market_page: 0,
            repair_quality: RepairQuality::Aftermarket,
            notice: "Осматривай лоты перед покупкой.".to_owned(),
            market_trend: 0,
            trend_message: "Рынок стабилен.".to_owned(),
            random_state: 0x5eed_1234,
        };
        game.refresh_market();
        game
    }

    pub fn inspect(&mut self, index: usize) {
        if let Some(offer) = self.market.get_mut(index) {
            if offer.inspected {
                self.notice = "Этот лот уже проверен.".to_owned();
            } else if self.cash < 700 {
                self.notice = "Не хватает 700 ₽ на диагностику.".to_owned();
            } else {
                self.cash -= 700;
                offer.inspected = true;
                let issues = offer
                    .faults
                    .iter()
                    .map(|fault| fault.name())
                    .collect::<Vec<_>>()
                    .join(", ");
                self.notice = format!(
                    "Диагностика: {}% АКБ, неисправности: {}.",
                    offer.battery_health, issues
                );
            }
        }
    }

    pub fn negotiate(&mut self, index: usize) {
        if index >= self.market.len() {
            return;
        }
        let roll = self.next_random() % 100;
        let chance = (50 + self.reputation / 2).clamp(0, 100) as u32;
        let offer = &mut self.market[index];
        if offer.seller_patience == 0 {
            self.notice = "Продавец больше не торгуется.".to_owned();
            return;
        }
        offer.bargaining_attempts += 1;
        offer.seller_patience -= 1;
        if roll < chance {
            let discount = (offer.price * 4 / 100).max(500);
            offer.price -= discount;
            self.notice = format!("Продавец уступил {} ₽.", discount);
        } else if offer.seller_patience == 0 {
            self.market.remove(index);
            self.notice = "Продавец отказался от сделки и снял лот.".to_owned();
        } else {
            self.notice = "Продавец отказал. Можно попробовать торг ещё раз.".to_owned();
        }
    }

    pub fn toggle_repair_quality(&mut self) {
        self.repair_quality = match self.repair_quality {
            RepairQuality::Aftermarket => RepairQuality::Original,
            RepairQuality::Original => RepairQuality::Aftermarket,
        };
        self.notice = format!(
            "Выбраны запчасти: {}. Это влияет на цену ремонта и продажи.",
            self.repair_quality.name()
        );
    }

    pub fn set_market_filter(&mut self, filter: MarketFilter) {
        self.market_filter = filter;
        self.market_page = 0;
    }

    pub fn diagnose_phone(&mut self, index: usize) {
        let Some(phone) = self.inventory.get_mut(index) else {
            return;
        };
        if phone.inspected {
            self.notice = "Диагностика этого телефона уже проведена.".to_owned();
            return;
        }
        if self.cash < 500 {
            self.notice = "Не хватает 500 ₽ на диагностику.".to_owned();
            return;
        }
        self.cash -= 500;
        phone.inspected = true;
        let issues = if phone.faults.is_empty() {
            "неисправностей нет".to_owned()
        } else {
            phone
                .faults
                .iter()
                .map(|fault| fault.name())
                .collect::<Vec<_>>()
                .join(", ")
        };
        self.notice = format!("Диагностика: АКБ {}%, {}.", phone.battery_health, issues);
    }

    pub fn buy(&mut self, index: usize) {
        if self.inventory.len() >= MAX_INVENTORY {
            self.notice = "В мастерской нет места (максимум 3 телефона).".to_owned();
            return;
        }
        let Some(offer) = self.market.get(index) else {
            return;
        };
        if self.cash < offer.price {
            self.notice = "Не хватает денег на этот лот.".to_owned();
            return;
        }
        let offer = self.market.remove(index);
        self.cash -= offer.price;
        let inspected = offer.inspected;
        self.inventory.push(Phone {
            model: offer.model,
            condition: offer.condition,
            faults: offer.faults,
            battery_health: offer.battery_health,
            storage_gb: offer.storage_gb,
            modified: false,
            repair_quality: None,
            inspected,
        });
        self.tab = Tab::Workshop;
        self.notice = if offer.inspected {
            format!("Куплен {}. Лот был проверен.", MODELS[offer.model].name)
        } else {
            format!(
                "Куплен {}. Осмотри телефон перед ремонтом.",
                MODELS[offer.model].name
            )
        };
    }

    pub fn repair(&mut self, index: usize) {
        let Some(phone) = self.inventory.get(index) else {
            return;
        };
        if !phone.inspected {
            self.notice = "Сначала проведи диагностику телефона.".to_owned();
            return;
        }
        if phone.faults.is_empty() {
            self.notice = "Этот телефон уже исправен.".to_owned();
            return;
        }
        let faults = phone.faults.clone();
        let base_cost = faults.iter().map(|fault| fault.repair_cost()).sum::<i32>();
        let cost = match self.repair_quality {
            RepairQuality::Aftermarket => base_cost,
            RepairQuality::Original => base_cost * 3 / 2,
        };
        if self.cash < cost {
            self.notice = format!("На ремонт нужно {} ₽.", cost);
            return;
        }
        self.cash -= cost;
        self.inventory[index].faults.clear();
        self.inventory[index].repair_quality = Some(self.repair_quality);
        if faults.contains(&Fault::Battery) {
            self.inventory[index].battery_health = 100;
        }
        self.reputation = match self.repair_quality {
            RepairQuality::Aftermarket => (self.reputation + 1).min(100),
            RepairQuality::Original => (self.reputation + 3).min(100),
        };
        self.notice = format!(
            "Ремонт на запчастях «{}» завершён за {} ₽.",
            self.repair_quality.name(),
            cost
        );
    }

    pub fn modify(&mut self, index: usize) {
        let Some(phone) = self.inventory.get(index) else {
            return;
        };
        if phone.modified {
            self.notice = "Модификация уже установлена.".to_owned();
            return;
        }
        if !phone.inspected {
            self.notice = "Сначала проведи диагностику телефона.".to_owned();
            return;
        }
        if !phone.faults.is_empty() {
            self.notice = "Сначала отремонтируй телефон.".to_owned();
            return;
        }
        const COST: i32 = 2_500;
        if self.cash < COST {
            self.notice = "Не хватает 2 500 ₽ на настройку.".to_owned();
            return;
        }
        self.cash -= COST;
        self.inventory[index].modified = true;
        self.reputation = (self.reputation - 1).max(0);
        let os = MODELS[self.inventory[index].model].os;
        self.notice = match os {
            Os::Ios => "Условный jailbreak установлен. Гарантия потеряна.".to_owned(),
            Os::Android => "Условный root-доступ получен. Гарантия потеряна.".to_owned(),
        };
    }

    pub fn sell(&mut self, index: usize) {
        let Some(phone) = self.inventory.get(index) else {
            return;
        };
        let phone = phone.clone();
        let value = self.estimate_sale(&phone);
        self.cash += value;
        self.inventory.remove(index);
        let reputable_sale = phone.faults.is_empty() && !phone.modified;
        self.reputation = (self.reputation + if reputable_sale { 2 } else { -1 }).clamp(0, 100);
        self.notice = format!("Телефон продан за {} ₽.", value);
    }

    pub fn estimate_sale(&self, phone: &Phone) -> i32 {
        let model = MODELS[phone.model];
        let mut value = device_value(
            model,
            phone.condition,
            phone.battery_health,
            phone.storage_gb,
        );
        value -= phone
            .faults
            .iter()
            .map(|fault| fault.repair_cost() * 3 / 2)
            .sum::<i32>();
        if phone.modified {
            value -= model.value / 10;
        }
        if let Some(quality) = phone.repair_quality {
            value += match quality {
                RepairQuality::Aftermarket => -(model.value * 4 / 100),
                RepairQuality::Original => model.value * 3 / 100,
            };
        }
        value = value * (88 + self.reputation / 4) / 100;
        value = value * (100 + self.market_trend as i32) / 100;
        value.max(1_000)
    }

    pub fn next_day(&mut self) {
        self.day += 1;
        self.cash -= DAILY_COSTS;
        if self.cash < 0 {
            self.reputation = (self.reputation - 3).max(0);
            self.notice = format!(
                "Долг по аренде и счетам: {} ₽. Репутация снизилась.",
                DAILY_COSTS
            );
        } else {
            self.notice = format!("Оплачены аренда и счета: {} ₽.", DAILY_COSTS);
        }
        self.market_trend = (self.next_random() % 17) as i8 - 8;
        self.trend_message = match self.market_trend {
            value if value >= 5 => "Спрос растёт: цены перепродажи выше.".to_owned(),
            value if value <= -5 => "Затишье на рынке: покупатели торгуются.".to_owned(),
            _ => "Рынок стабилен.".to_owned(),
        };
        self.refresh_market();
        self.market_page = 0;
    }

    fn refresh_market(&mut self) {
        self.market.clear();
        for listing in 0..9 {
            let model_index = self.next_random() as usize % MODELS.len();
            let model_index = match listing {
                0 => ios_model_index(self.next_random() as usize),
                1 => android_model_index(self.next_random() as usize),
                _ => model_index,
            };
            let condition = match self.next_random() % 4 {
                0 => Condition::Excellent,
                1 => Condition::Good,
                2 => Condition::Worn,
                _ => Condition::Damaged,
            };
            let battery_health = (55 + self.next_random() % 46) as u8;
            let storage_gb = match self.next_random() % 4 {
                0 => 64,
                1 => 128,
                2 => 256,
                _ => 512,
            };
            let mut faults = Vec::new();
            let fault_count = if self.next_random() % 100 < 30 { 2 } else { 1 };
            for _ in 0..fault_count {
                let fault = match self.next_random() % 6 {
                    0 => Fault::Battery,
                    1 => Fault::Screen,
                    2 => Fault::ChargingPort,
                    3 => Fault::Camera,
                    4 => Fault::Speaker,
                    _ => Fault::FaceId,
                };
                if !faults.contains(&fault) {
                    faults.push(fault);
                }
            }
            if battery_health < 72 && !faults.contains(&Fault::Battery) {
                faults.push(Fault::Battery);
            }
            let model = MODELS[model_index];
            let fair_value = device_value(model, condition, battery_health, storage_gb);
            let repair_cost = faults.iter().map(|fault| fault.repair_cost()).sum::<i32>();
            let trend_adjustment = fair_value * self.market_trend as i32 / 100;
            let price = (fair_value + trend_adjustment - repair_cost * 3 / 2 - 5_000)
                .max(model.value * 30 / 100);
            self.market.push(Offer {
                model: model_index,
                condition,
                faults,
                battery_health,
                storage_gb,
                price,
                inspected: false,
                bargaining_attempts: 0,
                seller_patience: 2,
            });
        }
    }

    pub fn visible_market_indices(&self) -> Vec<usize> {
        self.market
            .iter()
            .enumerate()
            .filter(|(_, offer)| self.market_filter.matches(MODELS[offer.model]))
            .map(|(index, _)| index)
            .skip(self.market_page * 3)
            .take(3)
            .collect()
    }

    pub fn market_page_count(&self) -> usize {
        let matching = self
            .market
            .iter()
            .filter(|offer| self.market_filter.matches(MODELS[offer.model]))
            .count();
        matching.div_ceil(3).max(1)
    }

    fn next_random(&mut self) -> u32 {
        let mut x = self.random_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.random_state = x;
        x
    }
}

fn ios_model_index(seed: usize) -> usize {
    let ios_indices = MODELS
        .iter()
        .enumerate()
        .filter_map(|(index, model)| (model.os == Os::Ios).then_some(index))
        .collect::<Vec<_>>();
    ios_indices[seed % ios_indices.len()]
}

fn android_model_index(seed: usize) -> usize {
    let android_indices = MODELS
        .iter()
        .enumerate()
        .filter_map(|(index, model)| (model.os == Os::Android).then_some(index))
        .collect::<Vec<_>>();
    android_indices[seed % android_indices.len()]
}

fn device_value(model: Model, condition: Condition, battery_health: u8, storage_gb: u16) -> i32 {
    let storage_factor = match storage_gb {
        64 => 0.90,
        128 => 1.0,
        256 => 1.12,
        _ => 1.22,
    };
    let battery_factor = 0.72 + battery_health as f32 * 0.0028;
    (model.value as f32 * condition.value_factor() * storage_factor * battery_factor) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buying_and_repairing_updates_cash_and_phone_state() {
        let mut game = Game::new();
        let offer = game.market[0].clone();
        game.inspect(0);
        game.buy(0);
        assert_eq!(game.cash, STARTING_CASH - offer.price - 700);
        assert_eq!(game.inventory.len(), 1);
        assert_eq!(game.inventory[0].faults, offer.faults);

        let cash_before_repair = game.cash;
        game.repair(0);
        let repair_cost = offer
            .faults
            .iter()
            .map(|fault| fault.repair_cost())
            .sum::<i32>();
        assert_eq!(game.cash, cash_before_repair - repair_cost);
        assert!(game.inventory[0].faults.is_empty());
    }

    #[test]
    fn jailbreak_and_root_are_blocked_until_repair_and_cost_money() {
        let mut game = Game::new();
        let android_offer = game
            .market
            .iter()
            .position(|offer| MODELS[offer.model].os == Os::Android);
        if let Some(index) = android_offer {
            game.buy(index);
            game.modify(0);
            assert!(!game.inventory[0].modified);
            game.diagnose_phone(0);
            game.repair(0);
            let cash_before = game.cash;
            game.modify(0);
            assert!(game.inventory[0].modified);
            assert_eq!(game.cash, cash_before - 2_500);
        } else {
            panic!("the initial market should contain an Android phone");
        }
    }

    #[test]
    fn inventory_capacity_prevents_buying_a_fourth_phone() {
        let mut game = Game::new();
        for index in 0..3 {
            let offer = game.market[index].clone();
            game.inventory.push(Phone {
                model: offer.model,
                condition: offer.condition,
                faults: offer.faults,
                battery_health: offer.battery_health,
                storage_gb: offer.storage_gb,
                modified: false,
                repair_quality: None,
                inspected: true,
            });
        }
        let cash_before = game.cash;
        game.buy(0);
        assert_eq!(game.inventory.len(), MAX_INVENTORY);
        assert_eq!(game.cash, cash_before);
    }

    #[test]
    fn inspection_is_charged_once_and_reveals_all_device_details() {
        let mut game = Game::new();
        let first_fault = game.market[0].faults[0];
        let battery_health = game.market[0].battery_health;
        game.inspect(0);
        assert!(game.market[0].inspected);
        assert_eq!(game.cash, STARTING_CASH - 700);
        assert!(game.notice.contains(first_fault.name()));
        assert!(game.notice.contains(&battery_health.to_string()));
        game.inspect(0);
        assert_eq!(game.cash, STARTING_CASH - 700);
    }

    #[test]
    fn advancing_the_day_charges_overhead_and_updates_market() {
        let mut game = Game::new();
        let initial_market = game.market.clone();
        game.next_day();
        assert_eq!(game.day, 2);
        assert_eq!(game.cash, STARTING_CASH - DAILY_COSTS);
        assert_eq!(game.market.len(), 9);
        assert_ne!(game.market, initial_market);
    }

    #[test]
    fn modification_reduces_resale_value_to_reflect_warranty_risk() {
        let mut game = Game::new();
        let android_offer = game
            .market
            .iter()
            .position(|offer| MODELS[offer.model].os == Os::Android)
            .unwrap();
        game.buy(android_offer);
        game.diagnose_phone(0);
        game.repair(0);
        let regular_value = game.estimate_sale(&game.inventory[0]);
        game.modify(0);
        let modified_value = game.estimate_sale(&game.inventory[0]);
        assert!(modified_value < regular_value);
    }

    #[test]
    fn market_has_a_broad_mix_of_phone_brands() {
        assert_eq!(MODELS.len(), 65);
        let brands = MODELS
            .iter()
            .map(|model| model.brand)
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(brands.len(), 7);
    }

    #[test]
    fn good_reputation_can_lower_the_asking_price_through_bargaining() {
        let mut game = Game::new();
        game.reputation = 100;
        let price_before = game.market[0].price;
        game.negotiate(0);
        assert!(game.market[0].price < price_before);
        assert_eq!(game.market[0].bargaining_attempts, 1);
        assert_eq!(game.market[0].seller_patience, 1);
    }

    #[test]
    fn original_parts_cost_more_and_preserve_more_resale_value() {
        let mut aftermarket_game = Game::new();
        let mut original_game = Game::new();
        aftermarket_game.cash = 1_000_000;
        original_game.cash = 1_000_000;
        original_game.repair_quality = RepairQuality::Original;
        aftermarket_game.inspect(0);
        original_game.inspect(0);
        aftermarket_game.buy(0);
        original_game.buy(0);

        let aftermarket_cash = aftermarket_game.cash;
        let original_cash = original_game.cash;
        aftermarket_game.repair(0);
        original_game.repair(0);
        assert!(original_game.cash < aftermarket_game.cash);

        let aftermarket_value = aftermarket_game.estimate_sale(&aftermarket_game.inventory[0]);
        let original_value = original_game.estimate_sale(&original_game.inventory[0]);
        assert!(original_value > aftermarket_value);
        assert!(original_cash > aftermarket_game.cash);
        assert!(aftermarket_cash > aftermarket_game.cash);
    }

    #[test]
    fn new_purchase_needs_paid_diagnostics_before_repair() {
        let mut game = Game::new();
        game.buy(0);
        let cash_before = game.cash;
        game.repair(0);
        assert_eq!(game.cash, cash_before);
        assert!(!game.inventory[0].inspected);
        game.diagnose_phone(0);
        assert!(game.inventory[0].inspected);
        assert_eq!(game.cash, cash_before - 500);
    }

    #[test]
    fn market_filters_and_pages_show_all_listings() {
        let mut game = Game::new();
        assert_eq!(game.market.len(), 9);
        assert_eq!(game.visible_market_indices().len(), 3);
        assert_eq!(game.market_page_count(), 3);
        let first_page = game.visible_market_indices();
        game.market_page = 1;
        let second_page = game.visible_market_indices();
        assert_eq!(second_page.len(), 3);
        assert!(first_page.iter().all(|index| !second_page.contains(index)));

        game.set_market_filter(MarketFilter::Ios);
        assert!(game
            .visible_market_indices()
            .iter()
            .all(|&index| MODELS[game.market[index].model].os == Os::Ios));
        assert!(game.market_page_count() >= 1);

        game.set_market_filter(MarketFilter::Android);
        assert!(game
            .visible_market_indices()
            .iter()
            .all(|&index| MODELS[game.market[index].model].os == Os::Android));
    }
}
