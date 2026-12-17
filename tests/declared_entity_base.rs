#[macro_use]
mod base_schema {
    #[nest_sea::EntityBase]
    #[derive(Clone, Debug)]
    pub struct BaseEntity {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: ::nest_sea::sea_orm::prelude::Uuid,
        pub created_at: ::nest_sea::sea_orm::prelude::DateTimeWithTimeZone,
        pub updated_at: ::nest_sea::sea_orm::prelude::DateTimeWithTimeZone,
        pub deleted_at: Option<::nest_sea::sea_orm::prelude::DateTimeWithTimeZone>,
    }
}

#[macro_use]
mod versioned_schema {
    #[nest_sea::EntityBase(extends = BaseEntity)]
    #[derive(Clone, Debug)]
    pub struct BaseVersionedEntity {
        pub version: i32,
    }
}

#[macro_use]
mod slug_schema {
    #[nest_sea::EntityBase(extends = BaseEntity)]
    #[derive(Clone, Debug)]
    pub struct BaseSlugEntity {
        #[sea_orm(unique)]
        pub slug: String,
    }
}

mod preferences {
    use nest_sea::sea_orm::{self, entity::prelude::*};

    #[nest_sea::Entity("preferences", extends = BaseVersionedEntity)]
    pub struct Model {
        #[Column]
        pub locale: String,
    }
}

mod catalog {
    use nest_sea::sea_orm::{self, entity::prelude::*};

    #[nest_sea::Entity("catalog", extends = BaseSlugEntity)]
    pub struct Model {
        #[Column]
        pub label: String,
    }
}

#[test]
fn declared_base_and_derived_columns_form_real_entities() {
    use nest_sea::sea_orm::{EntityName, Iden, Iterable};
    use std::collections::BTreeSet;
    assert_eq!(preferences::Entity.table_name(), "preferences");
    assert_eq!(catalog::Entity.table_name(), "catalog");
    let actual = preferences::Column::iter().map(|c| c.to_string()).collect::<BTreeSet<_>>();
    let expected = ["id", "created_at", "updated_at", "deleted_at", "version", "locale"]
        .into_iter().map(str::to_owned).collect::<BTreeSet<_>>();
    assert_eq!(actual, expected);
    let actual = catalog::Column::iter().map(|c| c.to_string()).collect::<BTreeSet<_>>();
    let expected = ["id", "created_at", "updated_at", "deleted_at", "slug", "label"]
        .into_iter().map(str::to_owned).collect::<BTreeSet<_>>();
    assert_eq!(actual, expected);
}
