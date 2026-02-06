use application::menu::service::{MenuService, MenuServiceImpl};
use infrastructure::datastore::postgres::menu_repo::{PgPool, PostgresMenuRepository};
use shaku::module;
use std::sync::Arc;

module! {
    pub AppModule {
        components = [MenuServiceImpl, PostgresMenuRepository],
        providers = []
    }
}
