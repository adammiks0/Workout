use std::collections::{HashMap, HashSet};

use crate::models::anatomy;

use super::anatomy::*;
use serde::{Deserialize, Serialize};

#[warn(unused)]
#[derive(Debug, Clone, PartialEq)]
// we will use that for 1 day - 3 days - 7 days
// that will took workouts,nutrions,sleep,stress
pub struct Afterworkout {
    workouts: Vec<Workout>,
    //avg sleep of week/month
    sleeps: Vec<sleep>,
    //avg nutrion of week/month
    nutrition: Vec<Nutrition>,
    //avg stress of week/month
    stress: Vec<u8>,
}

#[warn(unused)]
#[derive(Debug, Clone, PartialEq)]
//sleep how much time overall
//cardic so are u sleeping in alr position not like 2am or next day 8 pm
//rem,deep,wakenup false
pub struct sleep {
    // how much sleep
    time: u8,
    // when u went to sleep
    went: u8,
    //when u wake up
    wakeup: u8,
    //overall rem
    rem: u8,
}
#[warn(unused)]
#[derive(Debug, Clone, PartialEq)]
//after workout
pub struct Workout {
    //muscle worked will be summary determent by exercises and volume
    //time in gym we could also count that first 10min will be changing warming up etc and last 5min
    //will be changing or someshit but we wont do that
    time: u8,
    // it by sleep and nutrition stress heart beat
    exercises: Vec<Exercise>,
    overallFeel: u8,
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
    musclWork: Vec<MuscleWorked>,
}
//acc we probly could use hashmap
// we will use it for exercise,workout,afterworkout,rest
#[derive(Debug, Clone, PartialEq)]
pub struct MuscleWorked {
    //what worked
    pub muscle: Muscle,
    //how much u feel that
    pub soreness: u8,
    // volume (warmup sets will be not included)
    pub volume: u8,
}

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
