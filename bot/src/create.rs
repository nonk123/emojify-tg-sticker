use std::io::{Cursor, Seek, SeekFrom};

use emojify_tg_sticker::image::{ImageFormat, ImageReader};
use teloxide::{
    net::Download,
    payloads::CreateNewStickerSet,
    requests::MultipartRequest,
    types::{Document, InputFile, InputSticker, StickerFormat, StickerType},
};
use unicode_segmentation::UnicodeSegmentation as _;

use crate::prelude::*;

pub async fn start(bot: Bot, diag: DialogueFr, msg: Message) -> BotResult {
    let mess = format!(
        "Send me an identifier for the new emoji pack, e\\.g\\. {}",
        md::code_inline("my_awesome_dog")
    );

    bot.md_reply_to(&msg, mess).await?;
    diag.update(State::CreateReceivePackId).await?;

    Ok(())
}

pub async fn receive_pack_id(bot: Bot, diag: DialogueFr, msg: Message) -> BotResult {
    let pack_id = match msg.text().map(ToOwned::to_owned) {
        Some(basename) if (6..=24).contains(&basename.len()) && basename.is_ascii() => basename,
        _ => {
            bot.reply_to(&msg, "Expected 6 to 24 ASCII characters. Try again").await?;
            return Ok(());
        }
    };

    let pack_id = bot.emoji_pack_full_id(&pack_id).await?;

    if bot.get_sticker_set(&pack_id).await.is_ok() {
        let mess = "⚠️ This pack already exists. Send /cancel unless you wish to nuke it and overwrite its contents";
        bot.reply_to(&msg, mess).await?;
    }

    bot.reply_to(&msg, "Send me a regular emoji to tag every slice with. For example, if you're slicing a picture of your dog, 🐕 would be appropriate").await?;
    diag.update(State::CreateReceiveEmoji { pack_id }).await?;

    Ok(())
}

pub async fn receive_emoji(bot: Bot, diag: DialogueFr, pack_id: String, msg: Message) -> BotResult {
    let mut graphemes = if let Some(s) = msg.text() {
        s.graphemes(true)
    } else {
        bot.reply_to(&msg, "I need an emoji").await?;
        return Ok(());
    };

    let emoji = match (graphemes.next(), graphemes.next()) {
        (Some(g), None) if let Some(g) = emojis::get(g) => g.to_string(),
        _ => {
            bot.reply_to(&msg, "Not good. Try again").await?;
            return Ok(());
        }
    };

    let mess = "Now send me the picture you want to slice\\. Attach it as a document, _not as a photo_";
    bot.md_reply_to(&msg, mess).await?;

    let state = State::CreateReceivePicture { pack_id, emoji };
    diag.update(state).await?;

    Ok(())
}

pub async fn receive_picture(
    bot: Bot,
    diag: DialogueFr,
    (pack_id, emoji): (String, String),
    msg: Message,
) -> BotResult {
    let Some(pic) = msg.document() else {
        bot.reply_to(&msg, "Send the picture as a document").await?;
        return Ok(());
    };

    bot.reply_to(&msg, "Processing...").await?;

    let mess = if let Err(err) = upload_stickerset(pic.clone(), bot.clone(), &pack_id, &emoji, msg.clone()).await {
        format!(
            "Something went wrong; cancelling operation\\. Full error message:\n{}",
            &md::code_block(&err.to_string())
        )
    } else {
        format!(
            "All good\\! The emoji pack should be available within a minute at: t\\.me/addstickers/{}",
            md::escape(&pack_id)
        )
    };

    bot.md_reply_to(&msg, mess).await?;
    diag.exit().await?;

    Ok(())
}

async fn upload_stickerset(pic: Document, bot: Bot, pack_id: &str, emoji: &str, msg: Message) -> BotResult<()> {
    let file = bot.get_file(pic.file.id.clone()).await?;
    let mut data = Cursor::new(Vec::with_capacity(pic.file.size as usize));
    bot.download_file(&file.path, &mut data).await?;

    data.seek(SeekFrom::Start(0))?;

    let reader = ImageReader::new(data).with_guessed_format()?;
    let user_id = msg.from.clone().map(|x| x.id).ok_or("Failed to get sender id")?;
    let image = reader.decode()?;

    // TODO: allow customizing tile size (2nd parameter).
    let stickers: Vec<InputSticker> = emojify_tg_sticker::transform(&image, emojify_tg_sticker::EMOJI_DIMENSIONS)?
        .emojis
        .into_iter()
        .filter_map(|image| {
            let mut cursor = Cursor::new(Vec::<u8>::new());

            if image.write_to(&mut cursor, ImageFormat::Png).is_err() {
                return None;
            }

            if cursor.seek(SeekFrom::Start(0)).is_err() {
                return None;
            }

            Some(InputSticker {
                sticker: InputFile::read(cursor),
                format: StickerFormat::Static,
                emoji_list: vec![emoji.to_string()],
                mask_position: None,
                keywords: vec![],
            })
        })
        .collect();

    let req = CreateNewStickerSet {
        user_id,
        stickers,
        title: format!("{} | TODO: edit", pack_id),
        name: pack_id.to_string(),
        sticker_type: Some(StickerType::CustomEmoji),
        needs_repainting: None,
    };

    if bot.get_sticker_set(pack_id).await.is_ok() {
        bot.reply_to(&msg, "Nuking the existing pack...").await?;
        bot.delete_sticker_set(pack_id).await?;
    }

    bot.reply_to(&msg, "Uploading...").await?;
    MultipartRequest::new(bot.clone(), req).send().await?;

    Ok(())
}
