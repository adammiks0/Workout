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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MuscleInfoData {
    pub name: &'static str,
    pub group: &'static str,
    pub description: &'static str,
    pub anatomical_function: &'static str,
    pub movement_patterns: &'static [&'static str],
    pub image: Option<&'static str>,
}

pub trait MuscleInfo {
    fn info(&self) -> MuscleInfoData;

    fn name(&self) -> &'static str {
        self.info().name
    }

    fn description(&self) -> &'static str {
        self.info().description
    }

    fn group(&self) -> &'static str {
        self.info().group
    }

    fn image(&self) -> Option<&'static str> {
        self.info().image
    }

    fn anatomical_function(&self) -> &'static str {
        self.info().anatomical_function
    }

    fn movement_patterns(&self) -> &'static [&'static str] {
        self.info().movement_patterns
    }
}
//chatgpt
macro_rules! impl_muscle_info {
    ($type:ty, $group:literal, {
        $(
            $variant:ident => (
                $name:literal,
                $description:literal,
                $function:literal,
                [$($pattern:literal),* $(,)?]
            )
        ),* $(,)?
    }) => {
        impl MuscleInfo for $type {
            fn info(&self) -> MuscleInfoData {
                match self {
                    $(
                        Self::$variant => MuscleInfoData {
                            name: $name,
                            group: $group,
                            description: $description,
                            anatomical_function: $function,
                            movement_patterns: &[$($pattern),*],
                            image: None,
                        }
                    ),*
                }
            }
        }
    };
}
//chest
impl_muscle_info!(Chest, "Chest", {
    Upper => (
        "Upper Chest",
        "Clavicular portion of the pectoralis major.",
        "Shoulder flexion, horizontal adduction and internal rotation.",
        ["Horizontal Push", "Shoulder Flexion"]
    ),
    Mid => (
        "Mid Chest",
        "Sternocostal portion of the pectoralis major.",
        "Horizontal adduction of the shoulder.",
        ["Horizontal Push", "Horizontal Adduction"]
    ),
    Lower => (
        "Lower Chest",
        "Lower sternocostal fibers of the pectoralis major.",
        "Shoulder extension from a flexed position and horizontal adduction.",
        ["Decline Push", "Shoulder Extension"]
    ),
    SerratusAnterior => (
        "Serratus Anterior",
        "Muscle located along the lateral surface of the ribs.",
        "Scapular protraction, upward rotation and stabilization.",
        ["Scapular Protraction", "Scapular Upward Rotation"]
    ),
});
//back
impl_muscle_info!(Back, "Back", {
    Lats => (
        "Latissimus Dorsi",
        "Large superficial muscle covering much of the lower and lateral back.",
        "Shoulder extension, adduction and internal rotation.",
        ["Vertical Pull", "Horizontal Pull", "Shoulder Extension"]
    ),
    UpperTraps => (
        "Upper Trapezius",
        "Upper fibers of the trapezius.",
        "Scapular elevation and upward rotation.",
        ["Scapular Elevation", "Scapular Upward Rotation"]
    ),
    MidTraps => (
        "Middle Trapezius",
        "Middle fibers of the trapezius.",
        "Scapular retraction.",
        ["Scapular Retraction", "Horizontal Pull"]
    ),
    LowerTraps => (
        "Lower Trapezius",
        "Lower fibers of the trapezius.",
        "Scapular depression, retraction and upward rotation.",
        ["Scapular Depression", "Scapular Upward Rotation"]
    ),
    Rhomboids => (
        "Rhomboids",
        "Rhomboid major and minor muscles between the spine and scapula.",
        "Scapular retraction and downward rotation.",
        ["Scapular Retraction", "Horizontal Pull"]
    ),
    TeresMajor => (
        "Teres Major",
        "Muscle located along the inferior lateral border of the scapula.",
        "Shoulder extension, adduction and internal rotation.",
        ["Vertical Pull", "Shoulder Extension"]
    ),
    TeresMinor => (
        "Teres Minor",
        "One of the four rotator cuff muscles.",
        "Shoulder external rotation and stabilization.",
        ["External Rotation"]
    ),
    Infraspinatus => (
        "Infraspinatus",
        "Rotator cuff muscle located in the infraspinous fossa.",
        "Shoulder external rotation and stabilization.",
        ["External Rotation"]
    ),
    ErectorSpinae => (
        "Erector Spinae",
        "Group of muscles running along the vertebral column.",
        "Spinal extension and lateral flexion.",
        ["Hip Hinge", "Spinal Extension"]
    ),
    Multifidus => (
        "Multifidus",
        "Deep spinal stabilizing muscles along the vertebral column.",
        "Segmental spinal stabilization and extension.",
        ["Spinal Stabilization", "Spinal Extension"]
    ),
    QuadratusLumborum => (
        "Quadratus Lumborum",
        "Deep muscle located in the posterior abdominal wall.",
        "Lumbar lateral flexion and pelvic stabilization.",
        ["Lateral Flexion", "Core Stabilization"]
    ),
});
//Shoulders
impl_muscle_info!(Shoulders, "Shoulders", {
    FrontDelts => (
        "Anterior Deltoid",
        "Front portion of the deltoid muscle.",
        "Shoulder flexion and horizontal adduction.",
        ["Shoulder Flexion", "Overhead Push"]
    ),
    SideDelts => (
        "Lateral Deltoid",
        "Middle portion of the deltoid muscle.",
        "Shoulder abduction.",
        ["Shoulder Abduction"]
    ),
    RearDelts => (
        "Posterior Deltoid",
        "Rear portion of the deltoid muscle.",
        "Shoulder extension and horizontal abduction.",
        ["Horizontal Pull", "Shoulder Extension"]
    ),
    RotatorCuff => (
        "Rotator Cuff",
        "Functional group of four muscles stabilizing the shoulder joint.",
        "Dynamic stabilization and rotation of the shoulder.",
        ["External Rotation", "Internal Rotation", "Shoulder Stabilization"]
    ),
});
//biceps
impl_muscle_info!(Biceps, "Biceps", {
    LongHead => (
        "Biceps Long Head",
        "Long head of the biceps brachii.",
        "Elbow flexion, forearm supination and shoulder flexion assistance.",
        ["Elbow Flexion", "Supination"]
    ),
    ShortHead => (
        "Biceps Short Head",
        "Short head of the biceps brachii.",
        "Elbow flexion, forearm supination and shoulder flexion assistance.",
        ["Elbow Flexion", "Supination"]
    ),
    Brachialis => (
        "Brachialis",
        "Deep elbow flexor located beneath the biceps brachii.",
        "Primary elbow flexion regardless of forearm rotation.",
        ["Elbow Flexion"]
    ),
});
//triceps
impl_muscle_info!(Triceps, "Triceps", {
    LongHead => (
        "Triceps Long Head",
        "Long head of the triceps brachii.",
        "Elbow extension and shoulder extension.",
        ["Elbow Extension", "Shoulder Extension"]
    ),
    LateralHead => (
        "Triceps Lateral Head",
        "Lateral head of the triceps brachii.",
        "Elbow extension.",
        ["Elbow Extension"]
    ),
    MidialHead => (
        "Triceps Medial Head",
        "Medial head of the triceps brachii.",
        "Elbow extension and stabilization.",
        ["Elbow Extension"]
    ),
});
//Forearms
impl_muscle_info!(Forearms, "Forearms", {
    WristFlexors => (
        "Wrist Flexors",
        "Group of muscles responsible for wrist flexion.",
        "Wrist flexion and assistance in finger flexion.",
        ["Wrist Flexion", "Grip"]
    ),
    WristExtensors => (
        "Wrist Extensors",
        "Group of muscles responsible for wrist extension.",
        "Wrist extension and stabilization.",
        ["Wrist Extension"]
    ),
    Supinatorus => (
        "Supinators",
        "Muscles responsible for forearm supination.",
        "Rotate the forearm to turn the palm upward.",
        ["Supination"]
    ),
    Pronators => (
        "Pronators",
        "Pronator teres and pronator quadratus.",
        "Rotate the forearm to turn the palm downward.",
        ["Pronation"]
    ),
});
//abs
impl_muscle_info!(Abs, "Abs", {
    Upper => (
        "Upper Rectus Abdominis",
        "Upper region of the rectus abdominis.",
        "Trunk flexion and abdominal stabilization.",
        ["Trunk Flexion", "Core Stabilization"]
    ),
    Lower => (
        "Lower Rectus Abdominis",
        "Lower region of the rectus abdominis.",
        "Posterior pelvic tilt and trunk stabilization.",
        ["Posterior Pelvic Tilt", "Core Stabilization"]
    ),
    Transverse => (
        "Transverse Abdominis",
        "Deep abdominal muscle surrounding the trunk.",
        "Abdominal compression and trunk stabilization.",
        ["Core Stabilization", "Anti-Extension"]
    ),
});
//Obliques
impl_muscle_info!(Obliques, "Obliques", {
    ExternalObliques => (
        "External Obliques",
        "Superficial muscles located on the lateral abdominal wall.",
        "Trunk rotation, lateral flexion and abdominal compression.",
        ["Rotation", "Lateral Flexion", "Anti-Rotation"]
    ),
    InternalObliques => (
        "Internal Obliques",
        "Deep lateral abdominal muscles beneath the external obliques.",
        "Trunk rotation, lateral flexion and abdominal compression.",
        ["Rotation", "Lateral Flexion", "Anti-Rotation"]
    ),
});
//Quadriceps
impl_muscle_info!(Quadriceps, "Quadriceps", {
    RectusFemoris => (
        "Rectus Femoris",
        "Central superficial muscle of the quadriceps.",
        "Knee extension and hip flexion.",
        ["Knee Extension", "Hip Flexion", "Squat"]
    ),
    VastusLateralis => (
        "Vastus Lateralis",
        "Large muscle on the lateral side of the thigh.",
        "Knee extension.",
        ["Knee Extension", "Squat"]
    ),
    VastusMedalis => (
        "Vastus Medialis",
        "Muscle located on the medial side of the thigh.",
        "Knee extension and patellar stabilization.",
        ["Knee Extension", "Squat"]
    ),
    VastusIntermedius => (
        "Vastus Intermedius",
        "Deep quadriceps muscle beneath the rectus femoris.",
        "Knee extension.",
        ["Knee Extension", "Squat"]
    ),
});

//Hamstrings
impl_muscle_info!(Hamstrings, "Hamstrings", {
    BicepsFemorisLongHead => (
        "Biceps Femoris Long Head",
        "Long head of the lateral hamstring muscle.",
        "Hip extension and knee flexion.",
        ["Hip Hinge", "Knee Flexion"]
    ),
    BicepsFemorisShortHead => (
        "Biceps Femoris Short Head",
        "Short head of the lateral hamstring muscle.",
        "Knee flexion.",
        ["Knee Flexion"]
    ),
    Semitendinosus => (
        "Semitendinosus",
        "Medial hamstring muscle.",
        "Hip extension, knee flexion and internal rotation of the lower leg.",
        ["Hip Hinge", "Knee Flexion"]
    ),
    Semimembranosus => (
        "Semimembranosus",
        "Deep medial hamstring muscle.",
        "Hip extension, knee flexion and internal rotation of the lower leg.",
        ["Hip Hinge", "Knee Flexion"]
    ),
});

//Adductors
impl_muscle_info!(Adductors, "Adductors", {
    AdductorLongus => (
        "Adductor Longus",
        "Superficial medial thigh muscle.",
        "Hip adduction and assistance in hip flexion.",
        ["Hip Adduction"]
    ),
    AdductorBrevis => (
        "Adductor Brevis",
        "Short adductor muscle beneath the adductor longus.",
        "Hip adduction and assistance in hip flexion.",
        ["Hip Adduction"]
    ),
    AdductorMagnus => (
        "Adductor Magnus",
        "Large medial thigh muscle with adductor and hamstring portions.",
        "Hip adduction and hip extension.",
        ["Hip Adduction", "Hip Extension"]
    ),
    Gracilis => (
        "Gracilis",
        "Long thin muscle along the medial thigh.",
        "Hip adduction and knee flexion.",
        ["Hip Adduction", "Knee Flexion"]
    ),
    Pectineus => (
        "Pectineus",
        "Short muscle in the upper medial thigh.",
        "Hip adduction and flexion.",
        ["Hip Adduction", "Hip Flexion"]
    ),
});

//Calves
impl_muscle_info!(Calves, "Lower Leg", {
    GastrocnemiusMedialHead => (
        "Gastrocnemius Medial Head",
        "Medial head of the superficial calf muscle.",
        "Ankle plantarflexion and knee flexion.",
        ["Plantarflexion", "Knee Flexion"]
    ),
    GastrocnemiusLateralHead => (
        "Gastrocnemius Lateral Head",
        "Lateral head of the superficial calf muscle.",
        "Ankle plantarflexion and knee flexion.",
        ["Plantarflexion", "Knee Flexion"]
    ),
    Soleus => (
        "Soleus",
        "Deep calf muscle beneath the gastrocnemius.",
        "Ankle plantarflexion.",
        ["Plantarflexion"]
    ),
    TibialisAnterior => (
        "Tibialis Anterior",
        "Muscle located along the front of the lower leg.",
        "Ankle dorsiflexion and foot inversion.",
        ["Dorsiflexion"]
    ),
    TibialisPosterior => (
        "Tibialis Posterior",
        "Deep posterior lower leg muscle.",
        "Foot inversion, plantarflexion and arch support.",
        ["Inversion", "Plantarflexion"]
    ),
    Peroneals => (
        "Peroneal Muscles",
        "Fibularis longus and brevis muscles on the lateral lower leg.",
        "Foot eversion and ankle stabilization.",
        ["Eversion", "Ankle Stabilization"]
    ),
});

//Fingers
impl_muscle_info!(Fingers, "Fingers", {
    Grip => (
        "Grip Muscles",
        "Functional group of muscles involved in gripping objects.",
        "Finger flexion and grip force production.",
        ["Grip", "Finger Flexion"]
    ),
    FingerFlexor => (
        "Finger Flexors",
        "Muscles responsible for bending the fingers.",
        "Finger flexion.",
        ["Finger Flexion", "Grip"]
    ),
    FingerExtensors => (
        "Finger Extensors",
        "Muscles responsible for extending the fingers.",
        "Finger extension.",
        ["Finger Extension"]
    ),
});

//Teraz łączymy wszystko. Dzięki temu możesz wywoływać .info() bezpośrednio na Muscle.
impl MuscleInfo for Muscle {
    fn info(&self) -> MuscleInfoData {
        match self {
            Muscle::Chest(m) => m.info(),
            Muscle::Back(m) => m.info(),
            Muscle::Shoulders(m) => m.info(),
            Muscle::Biceps(m) => m.info(),
            Muscle::Triceps(m) => m.info(),
            Muscle::Forearms(m) => m.info(),
            Muscle::Abs(m) => m.info(),
            Muscle::Obliques(m) => m.info(),
            Muscle::Glutes(m) => m.info(),
            Muscle::Quadriceps(m) => m.info(),
            Muscle::Hamstrings(m) => m.info(),
            Muscle::Adductors(m) => m.info(),
            Muscle::Calves(m) => m.info(),
            Muscle::Fingers(m) => m.info(),
        }
    }
}
