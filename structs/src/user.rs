#[derive(Debug)]
pub struct User {
    pub username: String,
    pub email: String,
    pub sign_in_count: u64,
    pub user_type: UserType,
}

#[derive(Debug)]
pub enum UserType {
    User,
    Admin,
}

impl User {
    pub fn build_admin(username: String, email: String) -> User {
        let mut u = User::build(username, email);
        u.become_admin();
        u
    }

    pub fn build(username: String, email: String) -> User {
        User {
            username,
            email,
            sign_in_count: 0,
            user_type: UserType::User,
        }
    }

    pub fn sign_in(&mut self) {
        self.sign_in_count += 1;
    }

    pub fn change_username(&mut self, username: String) {
        self.username = username;
    }

    pub fn change_email(&mut self, email: String) {
        self.email = email;
    }

    pub fn become_admin(&mut self) {
        self.user_type = UserType::Admin;

        // match self.user_type {
        //     UserType::User => self.user_type = UserType::Admin,
        //     _ => panic!("User {} is already admin!", self.username),
        // }
    }
}
