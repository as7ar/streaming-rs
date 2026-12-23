//! 자동 재연결 WebSocket. 플랫폼은 [`Protocol`]만 구현

use std::future::Future;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::time::{Instant, MissedTickBehavior, interval, interval_at, sleep, timeout, timeout_at};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{
        Message,
        client::IntoClientRequest,
        http::{HeaderValue, header::SEC_WEBSOCKET_PROTOCOL},
    },
    MaybeTlsStream, WebSocketStream,
};

use crate::{Connection, Context, Control, Error, Event, Result};

const INITIAL_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(30);
/// 이보다 오래 유지된 연결이 끊기면 재연결 간격 초기화
const STABLE_AFTER: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub auto_reconnect: bool,
    /// 접속부터 핸드셰이크 완료까지의 제한 시간.
    pub connect_timeout: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self { auto_reconnect: true, connect_timeout: Duration::from_secs(20) }
    }
}

/// [`Protocol`]이 한 번의 처리 결과로 남기는 동작.
#[derive(Debug)]
pub struct Actions<T> {
    pub send: Vec<String>,
    pub emit: Vec<T>,
    pub errors: Vec<Error>,
    pub ready: bool,
    /// 연결을 끊고 (설정에 따라) 재연결
    pub close: Option<String>,
}

impl<T> Default for Actions<T> {
    fn default() -> Self {
        Self { send: Vec::new(), emit: Vec::new(), errors: Vec::new(), ready: false, close: None }
    }
}

pub trait Protocol: Send + 'static {
    type Message: Send + 'static;
    type Command: Send + 'static;

    /// 접속할 주소. 재연결할 때마다 다시 호출
    fn url(&mut self) -> impl Future<Output = Result<String>> + Send;

    /// 서버가 요구하는 WebSocket 서브프로토콜
    fn subprotocol(&self) -> Option<&'static str> {
        None
    }

    /// 기존 연결을 유지한 채 새 WebSocket으로 이전할 주소
    fn take_reconnect_url(&mut self) -> Option<String> {
        None
    }

    /// 이전용 WebSocket에서 새 세션의 Welcome을 수신했는지 여부
    fn reconnect_complete(&self) -> bool {
        false
    }

    fn on_open(&mut self, _actions: &mut Actions<Self::Message>) {}

    fn on_text(&mut self, text: &str, actions: &mut Actions<Self::Message>) -> Result<()>;

    /// 핸드셰이크 직후의 비동기 작업(이벤트 구독 등). `Err`면 연결 실패
    fn on_ready(&mut self) -> impl Future<Output = Result<Vec<Error>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// [`Protocol::on_tick`]을 부르는 간격.
    fn tick(&self) -> Duration {
        Duration::from_secs(1)
    }

    fn on_tick(&mut self, _actions: &mut Actions<Self::Message>) {}

    /// WebSocket ping 간격. 세 번 넘게 수신이 없으면 재연결
    fn keepalive(&self) -> Option<Duration> {
        None
    }

    /// WebSocket ping 프레임의 페이로드
    fn ping_payload(&self) -> Vec<u8> {
        Vec::new()
    }

    fn on_command(
        &mut self,
        _command: Self::Command,
        _actions: &mut Actions<Self::Message>,
    ) -> Result<()> {
        Err(Error::InvalidArgument("this connection takes no commands".into()))
    }

    /// 연결이 끊길 때. 여기서 남긴 메시지는 전달, 전송은 무시
    fn on_disconnect(&mut self, _actions: &mut Actions<Self::Message>) {}
}

/// 연결 시작. 첫 핸드셰이크가 끝나면 반환
pub async fn connect<P: Protocol>(
    protocol: P,
    options: Options,
) -> Result<Connection<P::Message, P::Command>> {
    Connection::spawn(move |context| run(protocol, options, context)).await
}

async fn run<P: Protocol>(
    mut protocol: P,
    options: Options,
    mut context: Context<P::Message, P::Command>,
) {
    let mut backoff = INITIAL_BACKOFF;
    let mut connected_before = false;
    loop {
        let mut ready = false;
        let started = Instant::now();
        let ended =
            session(&mut protocol, options, &mut context, connected_before, &mut ready).await;

        let mut actions = Actions::default();
        protocol.on_disconnect(&mut actions);
        deliver(&context, &mut actions);

        connected_before |= ready;
        // 붙자마자 끊기기를 반복할 때 1초마다 재시도하는 것 방지
        if ready && started.elapsed() >= STABLE_AFTER {
            backoff = INITIAL_BACKOFF;
        }

        let (reason, fatal) = match ended {
            Ok(End::ByUser) => {
                context.emit(Event::Disconnected { reason: None, will_reconnect: false });
                return;
            }
            Ok(End::ByPeer(reason)) => (reason, false),
            Err(error) => {
                if context.is_starting() {
                    context.fail(error);
                    return;
                }
                let (reason, fatal) = (error.to_string(), error.is_fatal());
                context.emit(Event::Error(error));
                (Some(reason), fatal)
            }
        };

        let will_reconnect = options.auto_reconnect && !fatal;
        context.emit(Event::Disconnected { reason, will_reconnect });
        if !will_reconnect {
            return;
        }

        let wait = sleep(backoff + jitter());
        tokio::pin!(wait);
        loop {
            tokio::select! {
                () = &mut wait => break,
                control = context.control.recv() => match control {
                    Some(Control::Command(_, reply)) => {
                        let _ = reply.send(Err(Error::Unavailable("reconnecting".into())));
                    }
                    Some(Control::Close) | None => return,
                },
            }
        }
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

/// 여러 연결이 동시에 다시 붙지 않게 분산 (0~499ms)
fn jitter() -> Duration {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos();
    Duration::from_millis(u64::from(nanos % 500))
}

enum End {
    ByUser,
    ByPeer(Option<String>),
}

fn deliver<T, C>(context: &Context<T, C>, actions: &mut Actions<T>) {
    for error in actions.errors.drain(..) {
        context.emit(Event::Error(error));
    }
    for message in actions.emit.drain(..) {
        context.emit(Event::Message(message));
    }
}

async fn session<P: Protocol>(
    protocol: &mut P,
    options: Options,
    context: &mut Context<P::Message, P::Command>,
    reconnect: bool,
    ready: &mut bool,
) -> Result<End> {
    let deadline = Instant::now() + options.connect_timeout;
    let timed_out = || Error::Unavailable("timed out while connecting".into());

    let mut socket = {
        let opening = timeout(options.connect_timeout, async {
            let url = protocol.url().await?;
            let mut request = url.into_client_request()?;
            if let Some(subprotocol) = protocol.subprotocol() {
                request
                    .headers_mut()
                    .insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(subprotocol));
            }
            let (socket, _) = connect_async(request).await?;
            Ok::<_, Error>(socket)
        });
        tokio::pin!(opening);
        loop {
            tokio::select! {
                result = &mut opening => break result.map_err(|_| timed_out())??,
                control = context.control.recv() => match control {
                    Some(Control::Command(_, reply)) => {
                        let _ = reply.send(Err(Error::Unavailable("not connected yet".into())));
                    }
                    Some(Control::Close) | None => return Ok(End::ByUser),
                },
            }
        }
    };

    let mut actions = Actions::default();
    protocol.on_open(&mut actions);

    let mut ticker = interval(protocol.tick());
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let ping_every = protocol.keepalive();
    let ping_interval = ping_every.unwrap_or(Duration::from_secs(3600));
    let mut pinger = interval_at(Instant::now() + ping_interval, ping_interval);
    let mut last_received = Instant::now();

    loop {
        for frame in actions.send.drain(..) {
            socket.send(Message::text(frame)).await?;
        }
        if actions.ready && !*ready {
            actions.ready = false;
            let errors = timeout(options.connect_timeout, protocol.on_ready())
                .await
                .map_err(|_| timed_out())??;
            *ready = true;
            context.ready();
            context.emit(Event::Connected { reconnect });
            actions.errors.extend(errors);
        }
        deliver(context, &mut actions);
        if let Some(reason) = actions.close.take() {
            let _ = socket.close(None).await;
            return finished(*ready, Some(reason));
        }

        tokio::select! {
            frame = socket.next() => {
                last_received = Instant::now();
                let text = match frame {
                    Some(Ok(Message::Text(text))) => text.as_str().to_owned(),
                    Some(Ok(Message::Binary(bytes))) => String::from_utf8_lossy(&bytes).into_owned(),
                    Some(Ok(Message::Close(frame))) => {
                        return finished(*ready, frame.map(|f| f.reason.as_str().to_owned()));
                    }
                    Some(Ok(_)) => continue,
                    Some(Err(error)) => return Err(error.into()),
                    None => return finished(*ready, None),
                };
                if let Err(error) = protocol.on_text(&text, &mut actions) {
                    // 핸드셰이크 거절은 연결 종료, 메시지 하나의 오류는 알림만
                    if error.is_fatal() {
                        return Err(error);
                    }
                    actions.errors.push(error);
                }
                if let Some(url) = protocol.take_reconnect_url() {
                    deliver(context, &mut actions);
                    socket = migrate(&mut socket, protocol, context, options, url).await?;
                    last_received = Instant::now();
                }
            }
            _ = ticker.tick() => {
                if !*ready && Instant::now() > deadline {
                    return Err(timed_out());
                }
                protocol.on_tick(&mut actions);
            }
            _ = pinger.tick(), if ping_every.is_some() => {
                if last_received.elapsed() > ping_every.unwrap_or_default() * 3 {
                    return finished(*ready, Some("ping timeout".into()));
                }
                socket.send(Message::Ping(protocol.ping_payload().into())).await?;
            }
            control = context.control.recv() => match control {
                Some(Control::Command(command, reply)) => {
                    let result = if *ready {
                        protocol.on_command(command, &mut actions)
                    } else {
                        Err(Error::Unavailable("not connected yet".into()))
                    };
                    let mut result = result;
                    for frame in actions.send.drain(..) {
                        if result.is_ok() {
                            result = socket.send(Message::text(frame)).await.map_err(Error::from);
                        }
                    }
                    let _ = reply.send(result);
                }
                Some(Control::Close) | None => {
                    let _ = socket.close(None).await;
                    return Ok(End::ByUser);
                }
            },
        }
    }
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn migrate<P: Protocol>(
    old_socket: &mut Socket,
    protocol: &mut P,
    context: &Context<P::Message, P::Command>,
    options: Options,
    url: String,
) -> Result<Socket> {
    let deadline = Instant::now() + options.connect_timeout;
    let timed_out = || Error::Unavailable("timed out while migrating WebSocket session".into());

    let request = {
        let mut request = url.into_client_request()?;
        if let Some(subprotocol) = protocol.subprotocol() {
            request
                .headers_mut()
                .insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(subprotocol));
        }
        request
    };

    let (mut new_socket, _) = timeout_at(deadline, connect_async(request))
        .await
        .map_err(|_| timed_out())??;
    let mut actions = Actions::default();

    loop {
        tokio::select! {
            frame = old_socket.next() => {
                match frame {
                    Some(Ok(Message::Text(text))) => {
                        if let Err(error) = protocol.on_text(text.as_str(), &mut actions) {
                            if error.is_fatal() {
                                return Err(error);
                            }
                            actions.errors.push(error);
                        }
                        deliver(context, &mut actions);
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        old_socket.send(Message::Pong(payload)).await?;
                    }
                    Some(Ok(Message::Close(frame))) => {
                        return Err(Error::Unavailable(format!(
                            "old WebSocket closed during migration: {}",
                            frame.map(|frame| frame.reason.to_string()).unwrap_or_default()
                        )));
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => return Err(error.into()),
                    None => return Err(Error::Unavailable("old WebSocket ended during migration".into())),
                }
            }
            frame = new_socket.next() => {
                match frame {
                    Some(Ok(Message::Text(text))) => {
                        if let Err(error) = protocol.on_text(text.as_str(), &mut actions) {
                            if error.is_fatal() {
                                return Err(error);
                            }
                            actions.errors.push(error);
                        }
                        if protocol.reconnect_complete() {
                            actions.ready = false;
                            let errors = timeout_at(deadline, protocol.on_ready())
                                .await
                                .map_err(|_| timed_out())??;
                            actions.errors.extend(errors);
                            deliver(context, &mut actions);
                            let _ = old_socket.close(None).await;
                            return Ok(new_socket);
                        }
                        deliver(context, &mut actions);
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        new_socket.send(Message::Pong(payload)).await?;
                    }
                    Some(Ok(Message::Close(frame))) => {
                        return Err(Error::Unavailable(format!(
                            "new WebSocket closed before migration completed: {}",
                            frame.map(|frame| frame.reason.to_string()).unwrap_or_default()
                        )));
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => return Err(error.into()),
                    None => return Err(Error::Unavailable("new WebSocket ended before migration completed".into())),
                }
            }
            () = tokio::time::sleep_until(deadline) => return Err(timed_out()),
        }
    }
}

fn finished(ready: bool, reason: Option<String>) -> Result<End> {
    if ready {
        Ok(End::ByPeer(reason))
    } else {
        Err(Error::Unavailable(format!(
            "closed before the handshake completed: {}",
            reason.unwrap_or_default()
        )))
    }
}
