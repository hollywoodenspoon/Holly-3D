//! The standalone building / bridge / doodad types and their defaults.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum BuildingKind {
    // Modern (14)
    GlassSkyscraper,
    #[default]
    OfficeBlock,
    BrickTenement,
    ApartmentBlock,
    Shop,
    GasStation,
    Warehouse,
    SawtoothFactory,
    ParkingGarage,
    School,
    Hospital,
    ModernChurch,
    WaterTower,
    Kiosk,
    // Medieval (12)
    CastleKeep,
    GuildHall,
    MarketHall,
    Tavern,
    StoneChapel,
    Windmill,
    Watermill,
    Forge,
    Stable,
    Granary,
    Gatehouse,
    WellHouse,
    // Bridges & infrastructure (5)
    ArchBridge,
    TrussBridge,
    Drawbridge,
    Quay,
    Crane,
    // Doodads & street props (13)
    Streetlamp,
    LanternPost,
    Car,
    Cart,
    MarketStall,
    BarrelCrates,
    Dumpster,
    SandbagWall,
    TankTrap,
    BarbedWire,
    Bench,
    Fountain,
    RubblePile,
    // Residential (13), appended so saved indices and seeds stay put
    Cottage,
    Bungalow,
    Farmhouse,
    LogCabin,
    AFrame,
    Villa,
    Victorian,
    ModernBox,
    RowHouses,
    Duplex,
    BeachHut,
    WalkUp,
    TowerBlock,
    // Commercial & office (17), appended after Residential
    CornerShop, Cafe, Diner, Restaurant, Bakery, Pharmacy,
    Supermarket, Mall, Hotel, Motel, Bank, Cinema,
    CarDealer, DriveThru, LowRiseOffice, MidRiseOffice, OfficeCampus,
    // Industrial & utilities (14)
    Factory, TruckDepot, SiloCluster, GrainElevator, Refinery, TankFarm, RecyclingYard,
    PowerPlant, WindTurbine, SolarFarm, PumpStation, Substation, PowerPylon, CellTower,
    // Services & transport (17)
    FireStation, PoliceStation, Clinic, University, Library, TownHall, PostOffice, Temple, Cemetery,
    BusStop, BusDepot, TrainStation, MetroEntrance, TramStop, AirportTerminal, ControlTower, HarbourOffice,
    // Parks & leisure (10)
    Playground, SportsCourt, SportsField, Stadium, SwimmingPool, Plaza, Monument, ParkPond, Bandstand, SkatePark,
    // Garden & lot details (16)
    Mailbox, GardenBeds, Hedge, PicketFence, Patio, Barbecue, SwingSet, Trampoline,
    GardenShed, Doghouse, WashingLine, WheelieBins, GardenGnome, HoseReel, BackyardPool, PorchSteps,
    // Rural (8)
    Barn, Greenhouse, Polytunnel, Henhouse, Haystacks, Orchard, Paddock, Beehives,
    // Furniture: seating & tables (10)
    DiningChair, OfficeChair, Armchair, BarStool, Sofa, SectionalSofa, DiningTable, CoffeeTable, SideTable, Desk,
    // Furniture: bedroom & storage (9)
    SingleBed, DoubleBed, BunkBed, Wardrobe, Dresser, Nightstand, Bookshelf, TvStand, DisplayCabinet,
    // Kitchen & bath (7)
    KitchenUnits, WallCabinets, KitchenIsland, Toilet, VanitySink, Bathtub, ShowerCubicle,
    // Lighting & decor (6)
    FloorLamp, PendantLight, RugAndPouf, Curtains, WallMirror, FloorPlant,
    // Appliances & electronics (16)
    Fridge, Cooker, Microwave, Dishwasher, WashingMachine, KettleToaster, CoffeeMachine, Television, PcSetup, Laptop, Speakers, AirConditioner, Radiator, Fan, VendingMachine, ArcadeCabinet,
    // Room shells (4)
    RoomShell, OpenPlanRoom, BathroomShell, Hallway,
    // Vehicles: road cars (8, three designs each)
    Sedan, Hatchback, Suv, Pickup, Van, SportsCar, Taxi, PoliceCar,
    // RTS Base (raised pad, build stages, faction packs; `rts`)
    Barracks, CommandCentre, BasePowerPlant, VehicleFactory, OreRefinery, StorageSilo, RadarCentre,
    Airfield, Helipad, NavalYard, TechLab, RepairBay,
    // RTS Base field works (dug into the ground, no pad; `rts::field`)
    SandbagLine, BlastBarriers, TWalls, Pillbox, Bunker, Foxhole, RazorWire, TankBarriers, MgNest, MortarPit, VehicleRevetment, Checkpoint, BaseGate, GuardTower, SearchlightTower, GunEmplacement, AaPit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Modern,
    Medieval,
    Infrastructure,
    Props,
    Residential,
    Commercial,
    Industrial,
    Services,
    Parks,
    Garden,
    Rural,
    Furniture,
    KitchenBath,
    Decor,
    Appliances,
    Rooms,
    Vehicles,
    Rts,
}

impl Category {
    pub const ALL: [Category; 18] = [Self::Rts, Self::Residential, Self::Commercial, Self::Industrial, Self::Services, Self::Parks, Self::Garden, Self::Rural, Self::Furniture, Self::KitchenBath, Self::Decor, Self::Appliances, Self::Rooms, Self::Vehicles, Self::Modern, Self::Medieval, Self::Infrastructure, Self::Props];
    pub fn label(self) -> &'static str {
        match self {
            Self::Modern => "Modern Buildings",
            Self::Medieval => "Medieval Buildings",
            Self::Infrastructure => "Bridges & Infrastructure",
            Self::Props => "Doodads & Street Props",
            Self::Residential => "Residential",
            Self::Commercial => "Commercial & Office",
            Self::Industrial => "Industrial & Utilities",
            Self::Services => "Services & Transport",
            Self::Parks => "Parks & Leisure",
            Self::Garden => "Garden & Lot",
            Self::Rural => "Rural & Farm",
            Self::Furniture => "Furniture",
            Self::KitchenBath => "Kitchen & Bath",
            Self::Decor => "Lighting & Decor",
            Self::Appliances => "Appliances & Electronics",
            Self::Rooms => "Room Shells",
            Self::Vehicles => "Vehicles",
            Self::Rts => "RTS Base",
        }
    }
    pub fn kinds(self) -> impl Iterator<Item = BuildingKind> {
        BuildingKind::ALL.into_iter().filter(move |k| k.category() == self)
    }
}

impl BuildingKind {
    pub const ALL: [BuildingKind; 228] = {
        use BuildingKind::*;
        [
            GlassSkyscraper,
            OfficeBlock,
            BrickTenement,
            ApartmentBlock,
            Shop,
            GasStation,
            Warehouse,
            SawtoothFactory,
            ParkingGarage,
            School,
            Hospital,
            ModernChurch,
            WaterTower,
            Kiosk,
            CastleKeep,
            GuildHall,
            MarketHall,
            Tavern,
            StoneChapel,
            Windmill,
            Watermill,
            Forge,
            Stable,
            Granary,
            Gatehouse,
            WellHouse,
            ArchBridge,
            TrussBridge,
            Drawbridge,
            Quay,
            Crane,
            Streetlamp,
            LanternPost,
            Car,
            Cart,
            MarketStall,
            BarrelCrates,
            Dumpster,
            SandbagWall,
            TankTrap,
            BarbedWire,
            Bench,
            Fountain,
            RubblePile,
            Cottage, Bungalow, Farmhouse, LogCabin, AFrame, Villa, Victorian,
            ModernBox, RowHouses, Duplex, BeachHut, WalkUp, TowerBlock,
            CornerShop, Cafe, Diner, Restaurant, Bakery, Pharmacy,
            Supermarket, Mall, Hotel, Motel, Bank, Cinema,
            CarDealer, DriveThru, LowRiseOffice, MidRiseOffice, OfficeCampus,
            Factory, TruckDepot, SiloCluster, GrainElevator, Refinery, TankFarm, RecyclingYard,
            PowerPlant, WindTurbine, SolarFarm, PumpStation, Substation, PowerPylon, CellTower,
            FireStation, PoliceStation, Clinic, University, Library, TownHall, PostOffice, Temple, Cemetery,
            BusStop, BusDepot, TrainStation, MetroEntrance, TramStop, AirportTerminal, ControlTower, HarbourOffice,
            Playground, SportsCourt, SportsField, Stadium, SwimmingPool, Plaza, Monument, ParkPond, Bandstand, SkatePark,
            Mailbox, GardenBeds, Hedge, PicketFence, Patio, Barbecue, SwingSet, Trampoline,
            GardenShed, Doghouse, WashingLine, WheelieBins, GardenGnome, HoseReel, BackyardPool, PorchSteps,
            Barn, Greenhouse, Polytunnel, Henhouse, Haystacks, Orchard, Paddock, Beehives,
            DiningChair, OfficeChair, Armchair, BarStool, Sofa, SectionalSofa, DiningTable, CoffeeTable, SideTable, Desk,
            SingleBed, DoubleBed, BunkBed, Wardrobe, Dresser, Nightstand, Bookshelf, TvStand, DisplayCabinet,
            KitchenUnits, WallCabinets, KitchenIsland, Toilet, VanitySink, Bathtub, ShowerCubicle,
            FloorLamp, PendantLight, RugAndPouf, Curtains, WallMirror, FloorPlant,
            Fridge, Cooker, Microwave, Dishwasher, WashingMachine, KettleToaster, CoffeeMachine, Television, PcSetup, Laptop, Speakers, AirConditioner, Radiator, Fan, VendingMachine, ArcadeCabinet,
            RoomShell, OpenPlanRoom, BathroomShell, Hallway,
            Sedan, Hatchback, Suv, Pickup, Van, SportsCar, Taxi, PoliceCar,
            Barracks, CommandCentre, BasePowerPlant, VehicleFactory, OreRefinery, StorageSilo, RadarCentre,
            Airfield, Helipad, NavalYard, TechLab, RepairBay,
            SandbagLine, BlastBarriers, TWalls, Pillbox, Bunker, Foxhole, RazorWire, TankBarriers, MgNest, MortarPit, VehicleRevetment, Checkpoint, BaseGate, GuardTower, SearchlightTower, GunEmplacement, AaPit,
        ]
    };

    pub fn category(self) -> Category {
        let i = self as usize;
        match i {
            0..=13 => Category::Modern,
            14..=25 => Category::Medieval,
            26..=30 => Category::Infrastructure,
            31..=43 => Category::Props,
            44..=56 => Category::Residential,
            57..=73 => Category::Commercial,
            74..=87 => Category::Industrial,
            88..=104 => Category::Services,
            105..=114 => Category::Parks,
            115..=130 => Category::Garden,
            131..=138 => Category::Rural,
            139..=157 => Category::Furniture,
            158..=164 => Category::KitchenBath,
            165..=170 => Category::Decor,
            171..=186 => Category::Appliances,
            187..=190 => Category::Rooms,
            191..=198 => Category::Vehicles,
            _ => Category::Rts,
        }
    }

    pub fn is_medieval(self) -> bool {
        use BuildingKind::*;
        self.category() == Category::Medieval
            || matches!(self, ArchBridge | Drawbridge | LanternPost | Cart | MarketStall | BarrelCrates | Fountain)
    }

    /// Whether Floors means anything for this type.
    pub fn has_floors(self) -> bool {
        use BuildingKind::*;
        (!matches!(self.category(), Category::Props | Category::Industrial | Category::Parks | Category::Garden | Category::Rural | Category::Furniture | Category::KitchenBath | Category::Decor | Category::Appliances | Category::Rooms | Category::Vehicles | Category::Rts) || matches!(self, SandbagWall)) && !matches!(self, LogCabin | AFrame | BeachHut | Cafe | Diner | Restaurant | Pharmacy | Supermarket | Bank | Cinema | CarDealer | DriveThru | Clinic | PostOffice | Temple | Cemetery | BusStop | BusDepot | MetroEntrance | TramStop | AirportTerminal)
    }
}
