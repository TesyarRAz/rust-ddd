use crate::menu::dto::{CreateMenuDto, MenuResponseDto, UpdateMenuDto};
use async_trait::async_trait;
use domain::common::pagination::{
    CursorRequest, CursorResponse, PaginationRequest, PaginationResponse,
};
use domain::menu::entity::Menu;
use domain::menu::repository::MenuRepository;
use shaku::{Component, Interface};
use std::sync::Arc;
use uuid::Uuid;

#[async_trait]
pub trait MenuService: Interface {
    async fn get_all_menus(&self) -> anyhow::Result<Vec<MenuResponseDto>>;
    async fn get_all_menus_paginated(
        &self,
        req: PaginationRequest,
    ) -> anyhow::Result<PaginationResponse<MenuResponseDto>>;
    async fn get_all_menus_cursor(
        &self,
        req: CursorRequest,
    ) -> anyhow::Result<CursorResponse<MenuResponseDto>>;
    async fn get_menu_by_id(&self, id: Uuid) -> anyhow::Result<Option<MenuResponseDto>>;
    async fn create_menu(&self, dto: CreateMenuDto) -> anyhow::Result<MenuResponseDto>;
    async fn update_menu(&self, id: Uuid, dto: UpdateMenuDto) -> anyhow::Result<MenuResponseDto>;
    async fn delete_menu(&self, id: Uuid) -> anyhow::Result<()>;
}

#[derive(Component)]
#[shaku(interface = MenuService)]
pub struct MenuServiceImpl {
    #[shaku(inject)]
    pub menu_repository: Arc<dyn MenuRepository>,
}

#[async_trait]
impl MenuService for MenuServiceImpl {
    async fn get_all_menus(&self) -> anyhow::Result<Vec<MenuResponseDto>> {
        let menus = self.menu_repository.find_all(None).await?;
        Ok(menus
            .into_iter()
            .map(|m| MenuResponseDto {
                id: m.id,
                name: m.name,
                description: m.description,
                price: m.price,
            })
            .collect())
    }

    async fn get_all_menus_paginated(
        &self,
        req: PaginationRequest,
    ) -> anyhow::Result<PaginationResponse<MenuResponseDto>> {
        let result = self.menu_repository.find_all_paginated(None, req).await?;
        Ok(PaginationResponse {
            value: result
                .value
                .into_iter()
                .map(|m| MenuResponseDto {
                    id: m.id,
                    name: m.name,
                    description: m.description,
                    price: m.price,
                })
                .collect(),
            page: result.page,
            total_pages: result.total_pages,
        })
    }

    async fn get_all_menus_cursor(
        &self,
        req: CursorRequest,
    ) -> anyhow::Result<CursorResponse<MenuResponseDto>> {
        let result = self.menu_repository.find_all_cursor(None, req).await?;
        Ok(CursorResponse {
            value: result
                .value
                .into_iter()
                .map(|m| MenuResponseDto {
                    id: m.id,
                    name: m.name,
                    description: m.description,
                    price: m.price,
                })
                .collect(),
            next_cursor: result.next_cursor,
        })
    }

    async fn get_menu_by_id(&self, id: Uuid) -> anyhow::Result<Option<MenuResponseDto>> {
        let menu = self.menu_repository.find_by_id(None, id).await?;
        Ok(menu.map(|m| MenuResponseDto {
            id: m.id,
            name: m.name,
            description: m.description,
            price: m.price,
        }))
    }

    async fn create_menu(&self, dto: CreateMenuDto) -> anyhow::Result<MenuResponseDto> {
        let menu = Menu {
            id: Uuid::new_v4(),
            name: dto.name,
            description: dto.description,
            price: dto.price,
        };
        let created = self.menu_repository.create(None, menu).await?;
        Ok(MenuResponseDto {
            id: created.id,
            name: created.name,
            description: created.description,
            price: created.price,
        })
    }

    async fn update_menu(&self, id: Uuid, dto: UpdateMenuDto) -> anyhow::Result<MenuResponseDto> {
        let menu = Menu {
            id,
            name: dto.name,
            description: dto.description,
            price: dto.price,
        };
        let updated = self.menu_repository.update(None, menu).await?;
        Ok(MenuResponseDto {
            id: updated.id,
            name: updated.name,
            description: updated.description,
            price: updated.price,
        })
    }

    async fn delete_menu(&self, id: Uuid) -> anyhow::Result<()> {
        self.menu_repository.delete(None, id).await
    }
}
