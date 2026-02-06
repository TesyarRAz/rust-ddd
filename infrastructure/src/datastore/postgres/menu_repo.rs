use crate::schema::menus;
use async_trait::async_trait;
use diesel::prelude::*;

use domain::common::TransactionContext;
use domain::menu::entity::Menu;
use domain::menu::repository::MenuRepository;
use shaku::Component;
use std::sync::Arc;
use uuid::Uuid;

use super::common::{PgPool, PostgresRepository};

#[derive(Queryable, Selectable, Insertable, AsChangeset)]
#[diesel(table_name = menus)]
pub struct MenuDbModel {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
}

impl From<Menu> for MenuDbModel {
    fn from(m: Menu) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
            price: m.price,
        }
    }
}

impl From<MenuDbModel> for Menu {
    fn from(m: MenuDbModel) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
            price: m.price,
        }
    }
}

#[derive(Component)]
#[shaku(interface = MenuRepository)]
pub struct PostgresMenuRepository {
    pub pool: Arc<PgPool>,
}

impl PostgresRepository for PostgresMenuRepository {
    fn pool(&self) -> &Arc<PgPool> {
        &self.pool
    }
}

#[async_trait]
impl MenuRepository for PostgresMenuRepository {
    async fn find_all(&self, ctx: Option<&mut TransactionContext>) -> anyhow::Result<Vec<Menu>> {
        let mut conn = self.get_conn(ctx)?;
        let results = menus::table.load::<MenuDbModel>(&mut *conn)?;
        Ok(results.into_iter().map(Into::into).collect())
    }

    async fn find_by_id(
        &self,
        ctx: Option<&mut TransactionContext>,
        id: Uuid,
    ) -> anyhow::Result<Option<Menu>> {
        let mut conn = self.get_conn(ctx)?;
        let result = menus::table
            .filter(menus::id.eq(id))
            .first::<MenuDbModel>(&mut *conn)
            .optional()?;
        Ok(result.map(Into::into))
    }

    async fn create(
        &self,
        ctx: Option<&mut TransactionContext>,
        menu: Menu,
    ) -> anyhow::Result<Menu> {
        let mut conn = self.get_conn(ctx)?;
        let model: MenuDbModel = menu.into();
        let result = diesel::insert_into(menus::table)
            .values(&model)
            .get_result::<MenuDbModel>(&mut *conn)?;
        Ok(result.into())
    }

    async fn update(
        &self,
        ctx: Option<&mut TransactionContext>,
        menu: Menu,
    ) -> anyhow::Result<Menu> {
        let mut conn = self.get_conn(ctx)?;
        let model: MenuDbModel = menu.into();
        let result = diesel::update(menus::table.filter(menus::id.eq(model.id)))
            .set(&model)
            .get_result::<MenuDbModel>(&mut *conn)?;
        Ok(result.into())
    }

    async fn delete(&self, ctx: Option<&mut TransactionContext>, id: Uuid) -> anyhow::Result<()> {
        let mut conn = self.get_conn(ctx)?;
        diesel::delete(menus::table.filter(menus::id.eq(id))).execute(&mut *conn)?;
        Ok(())
    }
}
