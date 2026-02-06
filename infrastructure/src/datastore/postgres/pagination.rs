#[macro_export]
macro_rules! paginate_offset {
    ($conn:expr, $req:expr, $query_factory:expr, $sort_factory:expr, $model:ty, $entity:ty) => {{
        use diesel::prelude::*;
        use domain::common::pagination::PaginationResponse;

        let page = $req.page.unwrap_or(1);
        let limit = $req.limit.unwrap_or(10);
        let offset = (page - 1) * limit;

        let total_items: i64 = $query_factory().count().get_result($conn)?;
        let total_pages = if total_items == 0 {
            0
        } else {
            (total_items as f64 / limit as f64).ceil() as i64
        };

        let query = $sort_factory($query_factory());
        let results = query.limit(limit).offset(offset).load::<$model>($conn)?;

        Ok(PaginationResponse {
            value: results.into_iter().map(Into::into).collect(),
            page,
            total_pages,
        })
    }};
}

#[macro_export]
macro_rules! paginate_cursor {
    ($conn:expr, $req:expr, $query_factory:expr, $cursor_applier:expr, $sort_factory:expr, $cursor_builder:expr, $model:ty, $entity:ty) => {{
        use base64::{Engine as _, engine::general_purpose};
        use diesel::prelude::*;
        use domain::common::pagination::CursorResponse;
        use uuid::Uuid;

        let limit = $req.limit.unwrap_or(10);
        let mut query = $query_factory();

        if let Some(cursor_str) = &$req.cursor {
            let decoded = general_purpose::STANDARD.decode(cursor_str)?;
            let cursor_val = String::from_utf8(decoded)?;
            let parts: Vec<&str> = cursor_val.split('|').collect();

            if parts.len() == 2 {
                let sort_val = parts[0];
                let id_val = Uuid::parse_str(parts[1])?;
                query = $cursor_applier(query, sort_val, id_val)?;
            }
        }

        query = $sort_factory(query);

        let results = query.limit(limit + 1).load::<$model>($conn)?;

        let has_next = results.len() > limit as usize;
        let items: Vec<$model> = results.into_iter().take(limit as usize).collect();

        let next_cursor = if has_next {
            if let Some(last) = items.last() {
                let sort_val = $cursor_builder(last);
                let cursor_str = format!("{}|{}", sort_val, last.id);
                Some(general_purpose::STANDARD.encode(cursor_str))
            } else {
                None
            }
        } else {
            None
        };

        Ok(CursorResponse {
            value: items.into_iter().map(Into::into).collect(),
            next_cursor,
        })
    }};
}
