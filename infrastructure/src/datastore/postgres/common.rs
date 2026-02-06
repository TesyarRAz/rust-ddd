use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use domain::common::TransactionContext;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

pub type PgPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub enum DbConnection<'a> {
    Pooled(r2d2::PooledConnection<ConnectionManager<PgConnection>>),
    Borrowed(&'a mut PgConnection),
}

impl<'a> Deref for DbConnection<'a> {
    type Target = PgConnection;

    fn deref(&self) -> &Self::Target {
        match self {
            DbConnection::Pooled(c) => c,
            DbConnection::Borrowed(c) => c,
        }
    }
}

impl<'a> DerefMut for DbConnection<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            DbConnection::Pooled(c) => c,
            DbConnection::Borrowed(c) => c,
        }
    }
}

pub trait PostgresRepository {
    fn pool(&self) -> &Arc<PgPool>;

    fn with_conn<F, T>(&self, ctx: Option<&mut TransactionContext>, f: F) -> anyhow::Result<T>
    where
        F: FnOnce(&mut PgConnection) -> QueryResult<T>,
    {
        match ctx {
            Some(c) => {
                let conn = c
                    .downcast_mut::<PgConnection>()
                    .ok_or_else(|| anyhow::anyhow!("Invalid transaction context"))?;
                f(conn).map_err(Into::into)
            }
            None => {
                let mut conn = self.pool().get().map_err(|e| anyhow::anyhow!(e))?;
                f(&mut conn).map_err(Into::into)
            }
        }
    }

    fn get_conn<'a>(
        &'a self,
        ctx: Option<&'a mut TransactionContext>,
    ) -> anyhow::Result<DbConnection<'a>> {
        match ctx {
            Some(c) => {
                let conn = c
                    .downcast_mut::<PgConnection>()
                    .ok_or_else(|| anyhow::anyhow!("Invalid transaction context"))?;
                Ok(DbConnection::Borrowed(conn))
            }
            None => {
                let conn = self.pool().get().map_err(|e| anyhow::anyhow!(e))?;
                Ok(DbConnection::Pooled(conn))
            }
        }
    }
}
