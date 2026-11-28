#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Muscle {
    Chest(Chest),
    Back(Back),
    Shoulders(Shoulders),
    Biceps(Biceps),
    Triceps(Triceps),
    Forearms(Forearms),
    Abs(Abs),
    Obliques(Obliques),
    Glutes(Glutes),
    Quadriceps(Quadriceps),
    Hamstrings(Hamstrings),
    Adductors(Adductors),
    Calves(Calves),
    Fingers(Fingers),
}
// do kazdego bedzie zdj i opis dołaczony ale mi sie teraz nie chce tego robic
// anatomy names
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Chest {
    Upper,
    Mid,
    Lower,
    SerratusAnterior,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Back {
    Lats,
    UpperTraps,
    MidTraps,
    LowerTraps,
    Rhomboids,
    TeresMajor,
    TeresMinor,
    Infraspinatus,
    ErectorSpinae,
    Multifidus,
    QuadratusLumborum,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shoulders {
    FrontDelts,
    SideDelts,
    RearDelts,
    RotatorCuff,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Biceps {
    LongHead,
    ShortHead,
    Brachialis,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Triceps {
    LongHead,
    LateralHead,
    MidialHead,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Forearms {
    WristFlexors,
    WristExtensors,
    Supinatorus,
    Pronators,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Abs {
    Upper,
    Lower,
    Transverse,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Obliques {
    ExternalObliques,
    InternalObliques,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glutes {
    GluteMax,
    GluteMed,
    GluteMin,
    DeepHipRotators,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Quadriceps {
    RectusFemoris,
    VastusLateralis,
    VastusMedalis,
    VastusIntermedius,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hamstrings {
    BicepsFemorisLongHead,
    BicepsFemorisShortHead,
    Semitendinosus,
    Semimembranosus,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Adductors {
    AdductorLongus,
    AdductorBrevis,
    AdductorMagnus,
    Gracilis,
    Pectineus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Calves {
    GastrocnemiusMedialHead,
    GastrocnemiusLateralHead,
    Soleus,
    TibialisAnterior,
    TibialisPosterior,
    Peroneals,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fingers {
    Grip,
    FingerFlexor,
    FingerExtensors,
}
