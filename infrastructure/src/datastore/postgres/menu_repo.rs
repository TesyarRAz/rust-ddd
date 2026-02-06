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

#[derive(Queryable, Selectable, Insertable, AsChangeset, Identifiable)]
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

use domain::common::pagination::{
    CursorRequest, CursorResponse, PaginationRequest, PaginationResponse,
};

#[async_trait]
impl MenuRepository for PostgresMenuRepository {
    async fn find_all(&self, ctx: Option<&mut TransactionContext>) -> anyhow::Result<Vec<Menu>> {
        let mut conn = self.get_conn(ctx)?;
        let results = menus::table.load::<MenuDbModel>(&mut *conn)?;
        Ok(results.into_iter().map(Into::into).collect())
    }
    async fn find_all_paginated(
        &self,
        ctx: Option<&mut TransactionContext>,
        req: PaginationRequest,
    ) -> anyhow::Result<PaginationResponse<Menu>> {
        let mut conn = self.get_conn(ctx)?;

        crate::paginate_offset!(
            &mut *conn,
            req,
            || -> menus::BoxedQuery<'static, diesel::pg::Pg> {
                let mut query = menus::table.into_boxed();
                if let Some(search) = &req.search_term {
                    query = query.filter(menus::name.ilike(format!("%{}%", search)));
                }
                query
            },
            |query: menus::BoxedQuery<'static, diesel::pg::Pg>| {
                let sort_by = req.sort_by.as_deref().unwrap_or("id");
                let sort_dir = req.sort_dir.as_deref().unwrap_or("asc");
                match (sort_by, sort_dir.to_lowercase().as_str()) {
                    ("name", "desc") => query.order(menus::name.desc()),
                    ("name", _) => query.order(menus::name.asc()),
                    ("price", "desc") => query.order(menus::price.desc()),
                    ("price", _) => query.order(menus::price.asc()),
                    (_, "desc") => query.order(menus::id.desc()),
                    _ => query.order(menus::id.asc()),
                }
            },
            MenuDbModel,
            Menu
        )
    }

    async fn find_all_cursor(
        &self,
        ctx: Option<&mut TransactionContext>,
        req: CursorRequest,
    ) -> anyhow::Result<CursorResponse<Menu>> {
        let mut conn = self.get_conn(ctx)?;

        crate::paginate_cursor!(
            &mut *conn,
            req,
            || -> menus::BoxedQuery<'static, diesel::pg::Pg> {
                let mut query = menus::table.into_boxed();
                if let Some(search) = &req.search_term {
                    query = query.filter(menus::name.ilike(format!("%{}%", search)));
                }
                query
            },
            |query: menus::BoxedQuery<'static, diesel::pg::Pg>,
             sort_val: &str,
             id_val: Uuid|
             -> anyhow::Result<menus::BoxedQuery<'static, diesel::pg::Pg>> {
                let sort_by = req.sort_by.as_deref().unwrap_or("id");
                let sort_dir = req.sort_dir.as_deref().unwrap_or("asc");
                match (sort_by, sort_dir.to_lowercase().as_str()) {
                    ("name", "desc") => Ok(query.filter(
                        menus::name.lt(sort_val.to_string()).or(menus::name
                            .eq(sort_val.to_string())
                            .and(menus::id.lt(id_val))),
                    )),
                    ("name", _) => Ok(query.filter(
                        menus::name.gt(sort_val.to_string()).or(menus::name
                            .eq(sort_val.to_string())
                            .and(menus::id.gt(id_val))),
                    )),
                    ("price", "desc") => {
                        let price_val = sort_val.parse::<i64>()?;
                        Ok(query.filter(
                            menus::price
                                .lt(price_val)
                                .or(menus::price.eq(price_val).and(menus::id.lt(id_val))),
                        ))
                    }
                    ("price", _) => {
                        let price_val = sort_val.parse::<i64>()?;
                        Ok(query.filter(
                            menus::price
                                .gt(price_val)
                                .or(menus::price.eq(price_val).and(menus::id.gt(id_val))),
                        ))
                    }
                    (_, "desc") => Ok(query.filter(menus::id.lt(id_val))),
                    _ => Ok(query.filter(menus::id.gt(id_val))),
                }
            },
            |query: menus::BoxedQuery<'static, diesel::pg::Pg>| {
                let sort_by = req.sort_by.as_deref().unwrap_or("id");
                let sort_dir = req.sort_dir.as_deref().unwrap_or("asc");
                match (sort_by, sort_dir.to_lowercase().as_str()) {
                    ("name", "desc") => query.order((menus::name.desc(), menus::id.desc())),
                    ("name", _) => query.order((menus::name.asc(), menus::id.asc())),
                    ("price", "desc") => query.order((menus::price.desc(), menus::id.desc())),
                    ("price", _) => query.order((menus::price.asc(), menus::id.asc())),
                    (_, "desc") => query.order(menus::id.desc()),
                    _ => query.order(menus::id.asc()),
                }
            },
            |last: &MenuDbModel| {
                let sort_by = req.sort_by.as_deref().unwrap_or("id");
                match sort_by {
                    "name" => last.name.clone(),
                    "price" => last.price.to_string(),
                    _ => last.id.to_string(),
                }
            },
            MenuDbModel,
            Menu
        )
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
