use super::user::*;

use std::collections::{HashMap, HashSet};
#[derive(Debug, Clone)]
pub struct User {
    id: u8,
    public_inf: Public,
    private_inf: Private,
}
#[derive(Debug, Clone, PartialEq)]
struct Public {
    nickname: String,
    bio: String,
    socials: Vec<String>,
}
#[derive(Debug, Clone, PartialEq)]
struct Private {
    name: String,
    email: String,
    age: Option<u8>,
    height: u8,
    bw: u8,
    sex: Sexuality,
    // zrobimy workouts jako hashmap by wyszukiwac po regeneracji/max wysilku/ dniu huj wie co dam
    workouts: HashMap<Afterworkout, u16>,
}

impl PrivateVerification for Private {
    fn age(&self) -> AgeVerification {
        if age <= 13 {
            //cant do it
        }
    }
    fn email(&self) -> EmailVerificatin {
        email = &self.to_String; // huj wie co robic potem to `zrobie`
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sexuality {
    Male,
    Female,
}
