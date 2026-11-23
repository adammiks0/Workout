#[derive(Debug, Clone)]
pub struct User {
    id: u8,
    name: String,
    email: String,
    age: Option<u8>,
    apple: bool,
    bio: String,
    sex: sexuality,
    height: u8,
    bw: u8,
}
#[derive(Debug, Clone)]
pub enum sexuality {
    Male,
    Female,
    Trans,
    X,
}
