use application::menu::service::MenuServiceImpl;
use infrastructure::datastore::postgres::menu_repo::PostgresMenuRepository;
use infrastructure::datastore::postgres::transaction::PostgresTransactionManager;
use shaku::module;

module! {
    pub AppModule {
        components = [MenuServiceImpl, PostgresMenuRepository, PostgresTransactionManager],
        providers = []
    }
}
