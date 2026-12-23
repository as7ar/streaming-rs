import type { ReactNode } from 'react';
import Link from '@docusaurus/Link';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import CodeBlock from '@theme/CodeBlock';
import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import styles from './index.module.css';

type Locale = 'en' | 'ko';

interface Platform {
  name: Record<Locale, string>;
  crate: string;
  summary: Record<Locale, string>;
  to: string;
}

const same = (text: string): Record<Locale, string> => ({ en: text, ko: text });

const PLATFORMS: Platform[] = [
  { name: { en: 'CHZZK', ko: '치지직' }, crate: 'chzzk-rs', summary: { en: 'Chat, donations, subscriptions, REST, OAuth', ko: '채팅, 후원, 구독, REST, OAuth' }, to: '/platforms/chzzk' },
  { name: { en: 'CIME', ko: '씨미' }, crate: 'cime-rs', summary: { en: 'Chat, donations, subscriptions', ko: '채팅, 후원, 구독' }, to: '/platforms/cime' },
  { name: same('SOOP'), crate: 'soop-rs', summary: { en: 'Chat, balloons', ko: '채팅, 별풍선' }, to: '/platforms/soop' },
  { name: { en: 'Toonation', ko: '투네이션' }, crate: 'toonation-rs', summary: { en: 'Donation alerts', ko: '후원 알림' }, to: '/platforms/toonation' },
  { name: { en: 'Weflab', ko: '위플랩' }, crate: 'weflab-rs', summary: { en: 'Donation alerts', ko: '후원 알림' }, to: '/platforms/weflab' },
  { name: same('YouTube'), crate: 'youtube-live-rs', summary: { en: 'Live chat, Super Chat', ko: '라이브 채팅, Super Chat' }, to: '/platforms/youtube' },
  { name: same('Twitch'), crate: 'twitch-live-rs', summary: same('Chat, EventSub, Helix'), to: '/platforms/twitch' },
];

const TEXT = {
  en: {
    description: 'Live chat and donation library for Rust',
    tagline: 'Live chat and donations from every platform, one way, in Rust',
    start: 'Quick start',
    docs: 'Read the docs',
    examples: 'Connect in a few lines',
    platforms: 'Platforms',
    features: [
      ['One interface', 'Every platform yields the same Event from next()'],
      ['Auto reconnect', 'Retries with backoff when a connection drops'],
      ['Only what you need', 'Pick platforms by feature, all off by default'],
    ],
  },
  ko: {
    description: '방송 채팅·후원 Rust 라이브러리',
    tagline: '방송 채팅·후원을 하나의 방식으로 받는 Rust 라이브러리',
    start: '빠른 시작',
    docs: '문서 보기',
    examples: '몇 줄이면 연결',
    platforms: '플랫폼',
    features: [
      ['하나의 방식', '모든 플랫폼에서 next()로 같은 Event 수신'],
      ['자동 재연결', '끊기면 간격을 늘려 가며 재시도'],
      ['필요한 것만', 'feature로 플랫폼 선택, 기본값은 모두 꺼짐'],
    ],
  },
};

const program = (imports: string, body: string) => `${imports}

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
${body}
    Ok(())
}`;

const simple = (path: string, type: string, connect: string) =>
  program(
    `use streaming_rs::{Event, ${path}::${type}};`,
    `    let mut stream = ${connect}.await?;

    while let Some(event) = stream.next().await {
        match event {
            Event::Message(message) => println!("{message:?}"),
            Event::Error(error) => eprintln!("{error}"),
            _ => {}
        }
    }`,
  );

const EXAMPLES = [
  { label: 'CHZZK', code: program(
    `use streaming_rs::{Event, chzzk::{Chzzk, chat::ChatEvent}};`,
    `    let mut chat = Chzzk::anonymous()?.connect_chat("channel_id").await?;

    while let Some(event) = chat.next().await {
        if let Event::Message(ChatEvent::Message(m)) = event {
            println!("{}: {}", m.nickname().unwrap_or("anonymous"), m.content);
        }
    }`) },
  { label: 'CIME', code: simple('cime', 'Cime', `Cime::builder("access_token", "refresh_token")
        .credentials("client_id", "client_secret")
        .connect()`) },
  { label: 'SOOP', code: simple('soop', 'Soop', 'Soop::connect("streamer_id")') },
  { label: 'Toonation', code: simple('toonation', 'Toonation', 'Toonation::connect("alertbox_key")') },
  { label: 'Weflab', code: simple('weflab', 'Weflab', 'Weflab::connect("page_key")') },
  { label: 'YouTube', code: simple('youtube', 'YouTube', 'YouTube::new("api_key")?.connect("video_id")') },
  { label: 'Twitch', code: simple('twitch', 'TwitchChat', 'TwitchChat::connect("channel")') },
  { label: 'EventSub', code: program(
    `use streaming_rs::twitch::{Helix, SubscriptionKind, TwitchEvents};`,
    `    let helix = Helix::new("client_id", "access_token")?;
    let me = helix.user_by_login("channel").await?;
    let kinds = [SubscriptionKind::Cheer, SubscriptionKind::Gift];
    let mut events = TwitchEvents::connect(helix, me.id, &kinds).await?;

    while let Some(event) = events.next().await {
        println!("{event:?}");
    }`) },
  { label: 'Multi', code: program(
    `use streaming_rs::{soop::Soop, twitch::TwitchChat};`,
    `    let mut soop = Soop::connect("streamer_id").await?;
    let mut twitch = TwitchChat::connect("channel").await?;

    loop {
        tokio::select! {
            Some(event) = soop.next() => println!("soop: {event:?}"),
            Some(event) = twitch.next() => println!("twitch: {event:?}"),
            else => break,
        }
    }`) },
];

export default function Home(): ReactNode {
  const { i18n } = useDocusaurusContext();
  const locale: Locale = i18n.currentLocale === 'ko' ? 'ko' : 'en';
  const text = TEXT[locale];

  return (
    <Layout description={text.description}>
      <div className={styles.home}>
      <header className={styles.hero}>
        <div className={styles.heroInner}>
          <div>
            <img className={styles.logo} src={useBaseUrl('/img/logo.svg')} alt="" />
            <h1 className={styles.title}>
              streaming<span>-rs</span>
            </h1>
            <p className={styles.tagline}>{text.tagline}</p>
            <div className={styles.actions}>
              <Link className="button button--primary button--lg" to="/getting-started/quick-start">
                {text.start}
              </Link>
              <Link className="button button--secondary button--lg" to="/intro">
                {text.docs}
              </Link>
            </div>
          </div>
          <div className={styles.install}>
            <CodeBlock language="bash">
              {'cargo add streaming-rs --features chzzk,soop\ncargo add tokio --features rt-multi-thread,macros'}
            </CodeBlock>
          </div>
        </div>
      </header>

      <main className={styles.main}>
        <section className={styles.features}>
          {text.features.map(([title, body]) => (
            <div key={title} className={styles.feature}>
              <h3>{title}</h3>
              <p>{body}</p>
            </div>
          ))}
        </section>

        <section>
          <h2 className={styles.heading}>{text.examples}</h2>
          <Tabs>
            {EXAMPLES.map(({ label, code }) => (
              <TabItem key={label} value={label} label={label}>
                <CodeBlock language="rust">{code}</CodeBlock>
              </TabItem>
            ))}
          </Tabs>
        </section>

        <section>
          <h2 className={styles.heading}>{text.platforms}</h2>
          <div className={styles.grid}>
            {PLATFORMS.map((p) => (
              <Link key={p.crate} className={styles.card} to={p.to}>
                <strong>{p.name[locale]}</strong>
                <code>{p.crate}</code>
                <span>{p.summary[locale]}</span>
              </Link>
            ))}
          </div>
        </section>
      </main>
      </div>
    </Layout>
  );
}
