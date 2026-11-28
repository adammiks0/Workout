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
    // workouts also will be public etc
}
#[derive(Debug, Clone, PartialEq)]
struct Private {
    name: String,
    email: String,
    age: Option<u8>,
    height: u8,
    bw: u8,
    sex: Sexuality,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Sexuality {
    Male,
    Female,
}

