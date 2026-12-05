use crate::models::anatomy;

use super::anatomy::*;
use serde::{Deserialize, Serialize};
//nutrition
//how u feel muscle after workout  1 day - 3 days - 7days
//sleep look up for each muscle then look at sleep avg for user then look at muscle how much sore
//they are and change it depending on user
//avg rest time between sets for user
#[warn(unused)]
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Nutrition {
    // we will do fitatu connection but for now manual typing calories,protein,fat,carbs
    cal: u8,
    protein: u8,
    fat: u8,
    carbs: u8,
}

#[warn(unused)]
#[derive(Debug, Clone, PartialEq)]
//after workout
pub struct Workout {
    //worked muscles or idk some shit
    muscles: Vec<MuscleWorked>,
    //time in gym we could also count that first 10min will be changing warming up etc and last 5min
    //will be changing or someshit but we wont do that
    time: u8,
    // it by sleep and nutrition stress heart beat
}

#[warn(unused)]
#[derive(Debug, Clone, PartialEq)]
struct Exercise {
    //time how much u need to do one exercise then we will probly do some shit like avg exercise for
    //u is idk 8mins so when u will calibrate workout we will give u aprox time u will spend in gym
    //depening ofc
    tExerc: u8,
    // how much u spend on rest time between sets and we will se avg for exercises
    tRest: u8,
    // hrrrrrrrrr so we will se if u pushed ur max or was it bad day but overall we will determent
    hr: Vec<u8>,
    // and muscles worked so wee will see if u did good or bad like if u dont feel chest but more
    // front delt then we will know the issue
    muscleWorked: Vec<MuscleWorked>,
}
//acc we probly could use hashmap
// we will use it for exercise,workout,afterworkout,rest
#[derive(Debug, Clone, PartialEq)]
struct MuscleWorked {
    muscle: anatomy::Muscle,
    //how much u feel the muscle after workout
    procent: u8,
}
