use super::rest::Afterworkout;
use std::{char, collections::hash_map};
#[derive(Debug, Clone)]
pub struct User {
    id: u8,
    password: String, //hash 256

    //   appleID
    public_inf: Public,
    private_inf: Private,
}
#[derive(Debug, Clone, PartialEq)]
struct Public {
    nickname: String,
    bio: String,
    phone_number: String, // +48 like country and then 9 digs as number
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
        //rest time needed will be diffrent for ages 5-8,9-13,14-18 etc
    }
    fn email(&self) -> EmailVerificatin {}
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sexuality {
    Male,
    Female,
}
//checking the @ in the email,reponses etc
// either response will be true or false or idk whats after the @
// -> (Option<String>, Bool)
fn checking_monkey(word: String) -> String {
    let words: Vec<char> = word.chars().collect();
    if words.contains(&'@') {
        for (k, i) in words.iter().enumerate() {
        }
    };
    return "".to_string();
}
