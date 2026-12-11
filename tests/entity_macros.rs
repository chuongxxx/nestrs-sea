mod user {
    use sea_orm::entity::prelude::*;

    #[nest_sea::data_sources::Entity("user", base_entity = true)]
    pub struct Model {
        #[Column]
        pub email: String,
        #[OneToMany("super::user_device::Entity", "Devices")]
        pub devices: Vec<super::user_device::Model>,
    }
}

mod user_device {
    use sea_orm::entity::prelude::*;

    #[nest_sea::data_sources::Entity("user_device", base_entity = true)]
    pub struct Model {
        #[Column(name = "user_id")]
        pub user_id: Uuid,
        #[ManyToOne("super::user::Entity", "User")]
        pub user: Option<super::user::Model>,
    }
}

#[test]
fn entity_macro_injects_base_columns_and_relations() {
    use sea_orm::{EntityName, Iden, Iterable, Related};

    assert_eq!(user::Entity.table_name(), "user");
    assert_eq!(user_device::Entity.table_name(), "user_device");

    let user_columns = user::Column::iter()
        .map(|column| column.to_string())
        .collect::<Vec<_>>();
    assert!(user_columns.contains(&"id".to_string()));
    assert!(user_columns.contains(&"created_at".to_string()));
    assert!(user_columns.contains(&"deleted_at".to_string()));
    assert!(user_columns.contains(&"email".to_string()));

    let device_columns = user_device::Column::iter()
        .map(|column| column.to_string())
        .collect::<Vec<_>>();
    assert!(device_columns.contains(&"user_id".to_string()));

    let _ = <user::Entity as Related<user_device::Entity>>::to();
    let _ = <user_device::Entity as Related<user::Entity>>::to();
}
