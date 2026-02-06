use crate::common::TransactionContext;
use crate::menu::entity::Menu;
use async_trait::async_trait;
use shaku::Interface;
use uuid::Uuid;

#[async_trait]
pub trait MenuRepository: Interface {
    async fn find_all(&self, ctx: Option<&mut TransactionContext>) -> anyhow::Result<Vec<Menu>>;
    async fn find_by_id(
        &self,
        ctx: Option<&mut TransactionContext>,
        id: Uuid,
    ) -> anyhow::Result<Option<Menu>>;
    async fn create(
        &self,
        ctx: Option<&mut TransactionContext>,
        menu: Menu,
    ) -> anyhow::Result<Menu>;
    async fn update(
        &self,
        ctx: Option<&mut TransactionContext>,
        menu: Menu,
    ) -> anyhow::Result<Menu>;
    async fn delete(&self, ctx: Option<&mut TransactionContext>, id: Uuid) -> anyhow::Result<()>;
}
