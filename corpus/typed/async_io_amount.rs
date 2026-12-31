#![allow(dead_code)]
#![warn(clippy::unused_io_amount)]

extern crate futures;
extern crate tokio;

use futures::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use std::io;
use tokio::io::{AsyncRead as TokioAsyncRead, AsyncReadExt as TokioAsyncReadExt};
use tokio::io::{AsyncWrite as TokioAsyncWrite, AsyncWriteExt as TokioAsyncWriteExt};

async fn futures_awaited_write<W: AsyncWrite + Unpin>(w: &mut W) {
    w.write(b"futures awaited write").await.unwrap();
}

async fn futures_awaited_read<R: AsyncRead + Unpin>(r: &mut R) {
    let mut buf = [0u8; 8];
    r.read(&mut buf).await.unwrap();
}

async fn futures_unawaited_write<W: AsyncWrite + Unpin>(w: &mut W) {
    w.write(b"futures unawaited write");
}

fn futures_async_closure<W: AsyncWrite + Unpin + 'static>(mut w: W) -> impl futures::Future<Output = io::Result<()>> {
    async move {
        w.write(b"futures try write").await?;
        Ok(())
    }
}

async fn futures_or_read<R: AsyncRead + Unpin>(r: &mut R) -> io::Result<()> {
    let mut buf = [0u8; 8];
    r.read(&mut buf).await.or(Err(io::Error::new(io::ErrorKind::Other, "read failed")))?;
    Ok(())
}

async fn tokio_awaited_write<W: TokioAsyncWrite + Unpin>(w: &mut W) {
    w.write(b"tokio awaited write").await.unwrap();
}

async fn tokio_awaited_read<R: TokioAsyncRead + Unpin>(r: &mut R) {
    let mut buf = [0u8; 8];
    r.read(&mut buf).await.unwrap();
}

async fn consumed_futures_write<W: AsyncWrite + Unpin>(w: &mut W) -> io::Result<()> {
    let count = w.write(b"consumed write").await?;
    std::hint::black_box(count);
    Ok(())
}

async fn exact_and_all_futures<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    r: &mut R,
    w: &mut W,
) -> io::Result<()> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf).await?;
    w.write_all(b"write all").await?;
    Ok(())
}

async fn exact_and_all_tokio<R: TokioAsyncRead + Unpin, W: TokioAsyncWrite + Unpin>(
    r: &mut R,
    w: &mut W,
) -> io::Result<()> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf).await?;
    w.write_all(b"write all").await?;
    Ok(())
}

struct LocalIo;

impl LocalIo {
    async fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Ok(1)
    }

    async fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Ok(1)
    }
}

async fn custom_same_name_is_quiet(io: &mut LocalIo) -> io::Result<()> {
    let mut buf = [0u8; 8];
    io.read(&mut buf).await?;
    io.write(b"custom").await?;
    Ok(())
}

#[allow(clippy::unused_io_amount)]
async fn locally_allowed<W: AsyncWrite + Unpin>(w: &mut W) {
    w.write(b"allowed").await.unwrap();
}

#[expect(clippy::unused_io_amount)]
async fn expected_quiet<R: AsyncRead + Unpin>(r: &mut R) {
    let mut buf = [0u8; 8];
    r.read(&mut buf).await.unwrap();
}

fn main() {}
