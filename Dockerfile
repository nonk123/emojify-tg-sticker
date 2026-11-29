FROM rust:1.100-trixie AS builder

WORKDIR /app

COPY . .
RUN cp bot/src/main.rs main.rs.bak && echo "fn main() {}" > bot/src/main.rs
RUN cargo fetch --locked
RUN cargo build --release --bin emojify-tg-sticker-bot
RUN rm bot/src/main.rs

RUN mv main.rs.bak bot/src/main.rs && touch bot/src/main.rs
RUN cargo build --release --bin emojify-tg-sticker-bot

FROM debian:trixie-slim AS runner

RUN apt update \
    && DEBIAN_FRONTEND=noninteractive apt-get install --yes ca-certificates \
    && DEBIAN_FRONTEND=noninteractive apt-get dist-upgrade --yes

COPY --from=builder /app/target/release/emojify-tg-sticker-bot /usr/local/bin/bot

CMD ["bot"]
