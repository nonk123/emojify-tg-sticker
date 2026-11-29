use teloxide::types::ParseMode;

use crate::prelude::*;

pub(crate) trait BotExt {
    async fn reply_to(&self, msg: &Message, contents: impl Into<String>) -> BotResult;
    async fn md_reply_to(&self, msg: &Message, contents: impl Into<String>) -> BotResult;
    async fn emoji_pack_full_id(&self, id_from_user: &str) -> BotResult<String>;
}

impl BotExt for Bot {
    async fn reply_to(&self, msg: &Message, contents: impl Into<String>) -> BotResult {
        self.send_message(msg.chat.id, contents.into()).await?;
        Ok(())
    }

    async fn md_reply_to(&self, msg: &Message, contents: impl Into<String>) -> BotResult {
        self.send_message(msg.chat.id, contents.into()).parse_mode(ParseMode::MarkdownV2).await?;
        Ok(())
    }

    async fn emoji_pack_full_id(&self, id_from_user: &str) -> BotResult<String> {
        let username = self.get_me().await?.user.username.clone().unwrap_or_else(String::new);
        Ok(format!("{}_by_{}", id_from_user, username))
    }
}
