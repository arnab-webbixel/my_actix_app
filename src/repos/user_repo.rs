use sea_orm::{EntityTrait, QueryFilter, ActiveModelTrait, ColumnTrait, Set, DatabaseConnection};
use crate::entities::user;
use uuid::Uuid;

pub struct UserRepo;

impl UserRepo {
    pub async fn find_by_email(
        db: &DatabaseConnection,
        email: &str,
    ) -> Result<Option<user::Model>, sea_orm::DbErr> {
        println!("Searching for user with email: {}", email);
        let result = user::Entity::find()
            .filter(user::Column::Email.eq(email.to_owned()))
            .one(db)
            .await;
        
        match &result {
            Ok(Some(user)) => println!("User found with id: {}", user.id),
            Ok(None) => println!("No user found with email: {}", email),
            Err(e) => println!("Database error in find_by_email: {:?}", e),
        }
        
        result
    }

    pub async fn find_by_id(
        db: &DatabaseConnection,
        id: Uuid,
    ) -> Result<Option<user::Model>, sea_orm::DbErr> {
        user::Entity::find_by_id(id).one(db).await
    }

    pub async fn create(
        db: &DatabaseConnection,
        email: String,
        password_hash: String,
    ) -> Result<user::Model, sea_orm::DbErr> {
        let user_id = Uuid::new_v4();
        let now = chrono::Utc::now();
        
        println!("Creating user with id: {}, email: {}", user_id, email);
        
        let model = user::ActiveModel {
            id: Set(user_id),
            email: Set(email.clone()),
            password_hash: Set(password_hash),
            created_at: Set(now.into()),
        };
        
        println!("About to insert user model into database");
        let result = model.insert(db).await;
        
        match &result {
            Ok(user) => println!("User successfully created with id: {}", user.id),
            Err(e) => println!("Failed to create user: {:?}", e),
        }
        
        result
    }
}