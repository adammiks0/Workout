use super::anatomy::Muscle;

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    exercises: Vec<UseExercise>,
    Image: Option<String>,
    description: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct UseExercise {
    name: String,
    exercise: CreatedExercise,
    pub WarmUpRestSeconds: Option<u32>,
    pub NormalRestSeconds: Option<u32>,
    Sets: Vec<ExerciseSet>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct ExerciseSet {
    pub set_number: u8,
    pub set_type: SetType,
    pub reps: RepScheme,
    pub rpe: Option<f32>,
    pub weight: Option<f32>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepScheme {
    Fixed(u16),
    Range { min: u16, max: u16 },
    Amrap,
    Timed { seconds: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetType {
    WarmUp,
    Working,
    TopSet,
    BackOff,
    DropSet,
    RestPause,
    Failure,
    Amrap,
    Cluster,
    Superset,
    GiantSet,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepType {
    // arms
    Left,
    Right,
    // Standard
    Normal,
    Alternating,
    Unilateral,

    // Advanced
    DropSet,
    RestPause,
    MyoReps,
    ClusterSet,
    ForcedReps,
    PartialReps,
    CheatReps,
    NegativeReps,

    // Calisthenics
    Explosive,
    Plyometric,
    Assisted,
    Weighted,
    Bodyweight,

    // Static
    Isometric,
    Hold,
    Eccentric,

    // Other
    Amrap,
    ToFailure,
    Timed,
    Other,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreatedExercise {
    pub id: u32,
    pub name: String,
    pub equipment: Vec<Equipment>,
    pub exercise_type: Vec<ExerciseType>,
    pub movement_patterns: Option<Vec<MovementPattern>>,
    pub muscles: Vec<MuscleInvolvement>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MuscleInvolvement {
    pub muscle: Muscle,
    pub activation: Option<u8>, // 0-100%
    pub role: MuscleRole,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MuscleRole {
    Primary,    // 90-100%
    Secondary,  // 40-89%
    Stabilizer, // 5-39%
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Equipment {
    // Bodyweight
    Bodyweight,
    ParallelBars,
    GymnasticRings,

    // Free weights
    Barbell,
    Dumbbell,
    Kettlebell,
    EZBar,
    TrapBar,
    WeightPlate,

    // Machines
    Machine,
    SmithMachine,
    CableMachine,
    LeverageMachine,
    //inne
    Bands,
    MedBall,
    BattleRope,
    Bosu,
    Cardio,
    Abroller,
    Other(String),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MovementPattern {
    HorizontalPush,
    VerticalPush,
    HorizontalPull,
    VerticalPull,

    Squat,
    Hinge,
    Lunge,

    HipExtension,
    KneeExtension,
    KneeFlexion,

    ElbowFlexion,
    ElbowExtension,

    ShoulderAbduction,
    ShoulderAdduction,
    ShoulderFlexion,
    ShoulderExtension,

    CoreFlexion,
    CoreExtension,
    CoreRotation,
    AntiRotation,
    AntiExtension,
    LateralFlexion,

    Carry,
    Locomotion,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExerciseType {
    // Strength
    Strength,
    Hypertrophy,
    Power,
    Endurance,

    // Calisthenics
    Calisthenics,
    StaticHold,
    Isometric,
    Dynamic,
    Skill,

    // Movement patterns
    Compound,
    Isolation,

    // Conditioning
    Cardio,
    Plyometric,
    Mobility,
    Stretching,
    Rehabilitation,
}
