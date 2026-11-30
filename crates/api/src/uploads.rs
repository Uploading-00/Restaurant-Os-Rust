//! Image uploads for catalog/menu items. WebP only, at most 2 MiB. Files are
//! stored on disk under `ROS_UPLOAD_DIR` (default `./uploads`) and served back
//! to authenticated sessions. Uploading needs `catalog.write`; the upload
//! itself is recorded in the audit log.

use std::path::PathBuf;

use actix_multipart::Multipart;
use actix_web::{HttpResponse, Responder, web};
use futures_util::StreamExt;
use ros_db::DbPool;
use ros_db::repositories::insert_audit;
use serde_json::json;
use uuid::Uuid;

use crate::auth_guard::{Authenticated, CatalogWrite};
use crate::error::ApiError;

/// Hard ceiling matching the documented contract (WebP ≤ 2 MiB).
const MAX_UPLOAD_BYTES: usize = 2 * 1024 * 1024;

fn upload_dir() -> PathBuf {
    std::env::var("ROS_UPLOAD_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("uploads"))
}

fn is_webp(bytes: &[u8]) -> bool {
    // RIFF container with a WEBP form type, per the WebP spec header.
    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
}

pub async fn upload_file(
    guard: CatalogWrite,
    pool: web::Data<DbPool>,
    mut payload: Multipart,
) -> Result<impl Responder, ApiError> {
    let mut file_bytes: Option<Vec<u8>> = None;
    while let Some(field) = payload.next().await {
        let mut field =
            field.map_err(|error| ApiError::BadRequest(format!("multipart error: {error}")))?;
        let mut bytes: Vec<u8> = Vec::new();
        while let Some(chunk) = field.next().await {
            let chunk =
                chunk.map_err(|error| ApiError::BadRequest(format!("multipart error: {error}")))?;
            if bytes.len() + chunk.len() > MAX_UPLOAD_BYTES {
                return Err(ApiError::BadRequest(format!(
                    "file exceeds the {MAX_UPLOAD_BYTES}-byte limit"
                )));
            }
            bytes.extend_from_slice(&chunk);
        }
        if file_bytes.is_none() {
            file_bytes = Some(bytes);
        }
    }

    let bytes = file_bytes.ok_or_else(|| ApiError::BadRequest("missing file field".to_owned()))?;
    if bytes.is_empty() {
        return Err(ApiError::BadRequest("empty file".to_owned()));
    }
    if !is_webp(&bytes) {
        return Err(ApiError::BadRequest(
            "only WebP images are accepted".to_owned(),
        ));
    }

    let id = Uuid::new_v4();
    let file_name = format!("{id}.webp");
    let dir = upload_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|error| ApiError::Internal(format!("upload dir: {error}")))?;
    std::fs::write(dir.join(&file_name), &bytes)
        .map_err(|error| ApiError::Internal(format!("write upload: {error}")))?;

    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    insert_audit(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        Some(guard.0.user_id),
        "upload.create",
        "upload",
        &id.to_string(),
    )
    .await
    .map_err(ApiError::from)?;

    Ok(HttpResponse::Created().json(json!({
        "file": file_name,
        "url": format!("/uploads/{file_name}"),
    })))
}

pub async fn get_file(
    _guard: Authenticated,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let name = path.into_inner();
    let valid_name = name
        .rsplit_once('.')
        .is_some_and(|(stem, extension)| extension == "webp" && Uuid::parse_str(stem).is_ok());
    if !valid_name {
        return Err(ApiError::BadRequest("invalid upload file name".to_owned()));
    }

    let path = upload_dir().join(&name);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(HttpResponse::Ok()
            .content_type("image/webp")
            .insert_header((
                "Content-Disposition",
                format!("inline; filename=\"{name}\""),
            ))
            .body(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(ApiError::NotFound),
        Err(error) => Err(ApiError::Internal(format!("read upload: {error}"))),
    }
}
