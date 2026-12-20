use crate::user::User;

mod user;

fn main() {
    let mut users = Vec::<Box<User>>::new();
    let u1 = User::build(
        String::from("sgbuslover1234"),
        String::from("sgbuslover1234@bus.com.sg"),
    );

    users.push(Box::from(u1));

    let u1 = &mut users[0];
    u1.sign_in();
    u1.change_username(String::from("SGBusLover1234"));
    u1.change_email(String::from("sg_bus_lover@bus.com.sg"));

    println!("{:?}", u1);

    let u2 = User::build_admin(
        String::from("sgbusloveradmin"),
        String::from("sgbusloveradmin1234@gmail.com"),
    );

    users.push(Box::from(u2));

    let Some(u2) = users.get_mut(1) else {
        println!("No user found");
        return;
    };

    u2.sign_in();
    println!("{:?}", u2);

    println!("{:#?}", users);
}
