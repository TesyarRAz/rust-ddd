use crate::menu::entity::Menu;
use async_trait::async_trait;
use shaku::Interface;
use uuid::Uuid;

#[async_trait]
pub trait MenuRepository: Interface {
    async fn find_all(&self) -> anyhow::Result<Vec<Menu>>;
    async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<Menu>>;
    async fn create(&self, menu: Menu) -> anyhow::Result<Menu>;
    async fn update(&self, menu: Menu) -> anyhow::Result<Menu>;
    async fn delete(&self, id: Uuid) -> anyhow::Result<()>;
}
