import type { ReactNode } from 'react';
import CodeBlock from '@theme-original/CodeBlock';
import type CodeBlockType from '@theme/CodeBlock';
import type { WrapperProps } from '@docusaurus/types';

type Props = WrapperProps<typeof CodeBlockType>;

const LABELS: Record<string, string> = { rust: 'Rust', toml: 'Cargo.toml', bash: 'Terminal', text: 'Text' };

export default function CodeBlockWrapper(props: Props): ReactNode {
  const language = props.language ?? props.className?.match(/language-(\w+)/)?.[1] ?? 'text';
  const title = props.title ?? (
    <span className={`code-label code-label--${language}`}>{LABELS[language] ?? language}</span>
  );
  return <CodeBlock {...props} title={title} showLineNumbers={props.showLineNumbers ?? language === 'rust'} />;
}
