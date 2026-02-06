// @generated automatically by Diesel CLI.

diesel::table! {
    menus (id) {
        id -> Uuid,
        name -> Varchar,
        description -> Nullable<Text>,
        price -> Int8,
    }
}
