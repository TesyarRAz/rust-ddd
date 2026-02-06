pub mod pagination;
use std::any::Any;

use futures::future::BoxFuture;
use shaku::Interface;

pub type TransactionContext = dyn Any + Send;

pub trait TransactionCallback: Send {
    fn run<'a>(
        self: Box<Self>,
        ctx: &'a mut TransactionContext,
    ) -> BoxFuture<'a, anyhow::Result<()>>;
}

impl<F> TransactionCallback for F
where
    F: for<'a> FnOnce(&'a mut TransactionContext) -> BoxFuture<'a, anyhow::Result<()>> + Send,
{
    fn run<'a>(
        self: Box<Self>,
        ctx: &'a mut TransactionContext,
    ) -> BoxFuture<'a, anyhow::Result<()>> {
        let f = *self;
        f(ctx)
    }
}

pub trait TransactionManager: Interface {
    fn execute<'a, 'b>(
        &'a self,
        f: Box<dyn TransactionCallback + 'b>,
    ) -> BoxFuture<'a, anyhow::Result<()>>
    where
        'b: 'a;
}
