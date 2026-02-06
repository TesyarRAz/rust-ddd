use crate::datastore::postgres::common::PgPool;
use diesel::prelude::*;
use domain::common::TransactionManager;
use futures::future::BoxFuture;
use shaku::Component;
use std::sync::Arc;

#[derive(Component)]
#[shaku(interface = TransactionManager)]
pub struct PostgresTransactionManager {
    pub pool: Arc<PgPool>,
}

impl TransactionManager for PostgresTransactionManager {
    fn execute<'a, 'b>(
        &'a self,
        f: Box<dyn domain::common::TransactionCallback + 'b>,
    ) -> BoxFuture<'a, anyhow::Result<()>>
    where
        'b: 'a,
    {
        Box::pin(async move {
            let mut conn = self.pool.get().map_err(|e| anyhow::Error::from(e))?;

            // Manually start transaction
            diesel::sql_query("BEGIN")
                .execute(&mut conn)
                .map_err(|e| anyhow::Error::from(e))?;

            // We must wrap the connection in a way that matches TransactionContext (dyn Any + Send).
            // DbConnection or just PgConnection?
            // PostgresRepository::with_conn expects access to downcast_ref<PgConnection>.
            // So we simply pass &mut conn as the context.

            // f is Box<dyn TransactionCallback>.
            // We call run(self, ctx) which consumes the box.
            let result = f.run(&mut *conn).await;

            match result {
                Ok(_) => {
                    // Commit
                    diesel::sql_query("COMMIT")
                        .execute(&mut conn)
                        .map_err(|e| anyhow::Error::from(e))?;
                    Ok(())
                }
                Err(e) => {
                    // Rollback
                    let _ = diesel::sql_query("ROLLBACK").execute(&mut conn);
                    Err(e)
                }
            }
        })
    }
}
