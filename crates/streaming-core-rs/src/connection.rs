use std::future::Future;

use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::{Error, Result};

/// 연결에서 나오는 이벤트. `T`는 플랫폼별 메시지
#[derive(Debug)]
pub enum Event<T> {
    Connected {
        reconnect: bool,
    },
    Message(T),
    /// 연결은 유지 또는 재시도
    Error(Error),
    Disconnected {
        reason: Option<String>,
        will_reconnect: bool,
    },
}

#[derive(Debug)]
pub enum Control<C> {
    Command(C, oneshot::Sender<Result<()>>),
    Close,
}

#[derive(Debug)]
pub struct Context<T, C> {
    events: mpsc::UnboundedSender<Event<T>>,
    ready: Option<oneshot::Sender<Result<()>>>,
    pub control: mpsc::UnboundedReceiver<Control<C>>,
}

impl<T, C> Context<T, C> {
    pub fn emit(&self, event: Event<T>) {
        let _ = self.events.send(event);
    }

    pub fn ready(&mut self) {
        if let Some(ready) = self.ready.take() {
            let _ = ready.send(Ok(()));
        }
    }

    /// 아직 `connect`가 기다리는 중이면 true.
    pub fn is_starting(&self) -> bool {
        self.ready.is_some()
    }

    /// 첫 연결 실패를 `connect`의 오류로 반환
    pub fn fail(&mut self, error: Error) {
        match self.ready.take() {
            Some(ready) => {
                let _ = ready.send(Err(error));
            }
            None => self.emit(Event::Error(error)),
        }
    }
}

/// 백그라운드 연결. drop하면 작업도 중지
///
/// 이벤트는 버리지 않고 쌓아 두므로 [`Connection::next`] 계속 호출 필요
#[derive(Debug)]
pub struct Connection<T, C = std::convert::Infallible> {
    events: mpsc::UnboundedReceiver<Event<T>>,
    control: mpsc::UnboundedSender<Control<C>>,
    task: Option<JoinHandle<()>>,
}

impl<T: Send + 'static, C: Send + 'static> Connection<T, C> {
    /// 작업을 띄우고 [`Context::ready`] 또는 [`Context::fail`]까지 대기
    pub async fn spawn<F, Fut>(run: F) -> Result<Self>
    where
        F: FnOnce(Context<T, C>) -> Fut,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        let (control_tx, control_rx) = mpsc::unbounded_channel();
        let (ready_tx, ready_rx) = oneshot::channel();
        let context = Context { events: event_tx, ready: Some(ready_tx), control: control_rx };
        let task = tokio::spawn(run(context));
        let connection = Self { events: event_rx, control: control_tx, task: Some(task) };
        ready_rx.await.map_err(|_| Error::Closed)??;
        Ok(connection)
    }

    /// 다음 이벤트. 연결이 완전히 끝나면 `None`.
    pub async fn next(&mut self) -> Option<Event<T>> {
        self.events.recv().await
    }

    pub async fn command(&self, command: C) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.control.send(Control::Command(command, tx)).map_err(|_| Error::Closed)?;
        rx.await.map_err(|_| Error::Closed)?
    }

    pub async fn close(mut self) {
        let _ = self.control.send(Control::Close);
        if let Some(task) = self.task.take() {
            let _ = task.await;
        }
    }
}

impl<T, C> Drop for Connection<T, C> {
    fn drop(&mut self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}
