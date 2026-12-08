use crate::{
    app::{App, Screen},
    geometry::read_limited,
    storage::PHOTOS,
};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{DynamicImage, ImageReader, Limits};
use rusqlite::params;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{io::Cursor, path::Path};
fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    ensure!(
        matches!(
            reader.format(),
            Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)
        ),
        "Use PNG or JPEG"
    );
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(72 * 1024 * 1024);
    reader.limits(limits);
    Ok(reader.decode()?)
}
pub fn command(a: &mut App, cmd: &str, args: &str) -> Result<bool> {
    match cmd {
        "attach-observation-photo" => {
            let (id, path) = args
                .split_once(' ')
                .context("attach-observation-photo ID FILE")?;
            let id = id.parse::<i64>()?;
            let bytes = read_limited(Path::new(path), 4 * 1024 * 1024)?;
            let im = decode(&bytes)?;
            let (w, h) = (im.width(), im.height());
            let preview = im.thumbnail(1280, 1280).to_rgb8();
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 86)
                .encode_image(&preview)?;
            let record = json!({"original_sha256":format!("{:x}",Sha256::digest(&bytes)),"original_dimensions":[w,h],"preview_sha256":format!("{:x}",Sha256::digest(&jpeg)),"preview_jpeg":STANDARD.encode(jpeg),"classification":"operator-supplied photograph","processing":"RGB thumbnail, metadata omitted"});
            let count=a.store.db.execute("UPDATE research SET attachment=json_set(attachment,'$.photograph',json(?1)) WHERE id=?2 AND origin='personal observation' AND json_type(attachment,'$.photograph') IS NULL AND length(attachment)<4000000",params![record.to_string(),id])?;
            ensure!(
                count == 1,
                "Requires a personal observation with space for its first photograph"
            );
            a.message = format!("Photograph attached to observation {id}");
        }
        "observation-photo" => {
            let id = args.parse::<i64>()?;
            let (encoded,hash):(String,String)=a.store.db.query_row("SELECT json_extract(attachment,'$.photograph.preview_jpeg'),json_extract(attachment,'$.photograph.preview_sha256') FROM research WHERE id=?1 AND length(attachment)<=8388608",[id],|r|Ok((r.get(0)?,r.get(1)?))).context("Observation photograph unavailable")?;
            let bytes = STANDARD.decode(encoded)?;
            ensure!(
                format!("{:x}", Sha256::digest(&bytes)) == hash,
                "Photograph digest mismatch"
            );
            let im = decode(&bytes)?;
            a.images.truncate(PHOTOS.len());
            a.monochrome.truncate(PHOTOS.len());
            if a.protocol == "Monochrome luminance" {
                a.monochrome.push(im.thumbnail(320, 320).to_luma8());
            }
            let pick = a
                .cad_renderer
                .picker
                .clone()
                .unwrap_or_else(ratatui_image::picker::Picker::halfblocks);
            a.images.push(pick.new_resize_protocol(im));
            a.playing = false;
            a.screen = Screen::ObservationPhoto(id);
            a.message.clear();
        }
        _ => return Ok(false),
    }
    Ok(true)
}
