import type { ReactNode } from 'react';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import CodeBlock from '@theme/CodeBlock';
import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import styles from './index.module.css';

interface Platform {
  name: string;
  crate: string;
  summary: string;
  to: string;
}

const PLATFORMS: Platform[] = [
  { name: '치지직', crate: 'chzzk-rs', summary: '채팅, 후원, 구독, REST, OAuth', to: '/platforms/chzzk' },
  { name: 'SOOP', crate: 'soop-rs', summary: '채팅, 별풍선', to: '/platforms/soop' },
  { name: '투네이션', crate: 'toonation-rs', summary: '후원 알림', to: '/platforms/toonation' },
  { name: '위플랩', crate: 'weflab-rs', summary: '후원 알림', to: '/platforms/weflab' },
  { name: 'YouTube', crate: 'youtube-live-rs', summary: '라이브 채팅, Super Chat', to: '/platforms/youtube' },
  { name: 'Twitch', crate: 'twitch-live-rs', summary: '채팅, EventSub, Helix', to: '/platforms/twitch' },
];

const FEATURES: [string, string][] = [
  ['하나의 방식', '모든 플랫폼에서 next()로 같은 Event 수신'],
  ['자동 재연결', '끊기면 간격을 늘려 가며 재시도'],
  ['필요한 것만', 'feature로 플랫폼 선택, 기본값은 모두 꺼짐'],
];

const example = (path: string, type: string, connect: string) => `use streaming_rs::{Event, ${path}::${type}};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let mut stream = ${connect}.await?;

    while let Some(event) = stream.next().await {
        match event {
            Event::Message(message) => println!("{message:?}"),
            Event::Error(error) => eprintln!("{error}"),
            _ => {}
        }
    }
    Ok(())
}`;

const EXAMPLES = [
  { label: 'SOOP', code: example('soop', 'Soop', 'Soop::connect("스트리머ID")') },
  { label: '투네이션', code: example('toonation', 'Toonation', 'Toonation::connect("알림창키")') },
  { label: '위플랩', code: example('weflab', 'Weflab', 'Weflab::connect("페이지키")') },
  { label: 'Twitch', code: example('twitch', 'TwitchChat', 'TwitchChat::connect("channel")') },
];

export default function Home(): ReactNode {
  return (
    <Layout description="방송 채팅·후원 Rust 라이브러리">
      <header className={styles.hero}>
        <div className={styles.heroInner}>
          <div>
            <img className={styles.logo} src={useBaseUrl('/img/logo.svg')} alt="" />
            <h1 className={styles.title}>
              streaming<span>-rs</span>
            </h1>
            <p className={styles.tagline}>방송 채팅·후원을 하나의 방식으로 받는 Rust 라이브러리</p>
            <div className={styles.actions}>
              <Link className="button button--primary button--lg" to="/getting-started/quick-start">
                빠른 시작
              </Link>
              <Link className="button button--secondary button--lg" to="/intro">
                문서 보기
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
          {FEATURES.map(([title, body]) => (
            <div key={title} className={styles.feature}>
              <h3>{title}</h3>
              <p>{body}</p>
            </div>
          ))}
        </section>

        <section>
          <h2 className={styles.heading}>몇 줄이면 연결</h2>
          <Tabs>
            {EXAMPLES.map(({ label, code }) => (
              <TabItem key={label} value={label} label={label}>
                <CodeBlock language="rust">{code}</CodeBlock>
              </TabItem>
            ))}
          </Tabs>
        </section>

        <section>
          <h2 className={styles.heading}>플랫폼</h2>
          <div className={styles.grid}>
            {PLATFORMS.map((p) => (
              <Link key={p.crate} className={styles.card} to={p.to}>
                <strong>{p.name}</strong>
                <code>{p.crate}</code>
                <span>{p.summary}</span>
              </Link>
            ))}
          </div>
        </section>
      </main>
    </Layout>
  );
}
