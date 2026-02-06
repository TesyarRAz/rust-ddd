use crate::schema::menus;
use async_trait::async_trait;
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use domain::menu::entity::Menu;
use domain::menu::repository::MenuRepository;
use shaku::{Component, Interface};
use std::sync::Arc;
use uuid::Uuid;

pub type PgPool = r2d2::Pool<ConnectionManager<PgConnection>>;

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

#[async_trait]
impl MenuRepository for PostgresMenuRepository {
    async fn find_all(&self) -> anyhow::Result<Vec<Menu>> {
        let mut conn = self.pool.get()?;
        let results = menus::table.load::<MenuDbModel>(&mut conn)?;
        Ok(results.into_iter().map(Into::into).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<Menu>> {
        let mut conn = self.pool.get()?;
        let result = menus::table
            .filter(menus::id.eq(id))
            .first::<MenuDbModel>(&mut conn)
            .optional()?;
        Ok(result.map(Into::into))
    }

    async fn create(&self, menu: Menu) -> anyhow::Result<Menu> {
        let mut conn = self.pool.get()?;
        let model: MenuDbModel = menu.into();
        let result = diesel::insert_into(menus::table)
            .values(&model)
            .get_result::<MenuDbModel>(&mut conn)?;
        Ok(result.into())
    }

    async fn update(&self, menu: Menu) -> anyhow::Result<Menu> {
        let mut conn = self.pool.get()?;
        let model: MenuDbModel = menu.into();
        let result = diesel::update(menus::table.filter(menus::id.eq(model.id)))
            .set(&model)
            .get_result::<MenuDbModel>(&mut conn)?;
        Ok(result.into())
    }

    async fn delete(&self, id: Uuid) -> anyhow::Result<()> {
        let mut conn = self.pool.get()?;
        diesel::delete(menus::table.filter(menus::id.eq(id))).execute(&mut conn)?;
        Ok(())
    }
}
