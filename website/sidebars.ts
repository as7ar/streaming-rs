import type { SidebarsConfig } from '@docusaurus/plugin-content-docs';

const sidebars: SidebarsConfig = {
  docs: [
    'intro',
    { type: 'category', label: '시작하기', collapsed: false, items: ['getting-started/installation', 'getting-started/quick-start'] },
    { type: 'category', label: '개념', collapsed: false, items: ['concepts/events', 'concepts/errors', 'concepts/secrets'] },
    {
      type: 'category',
      label: '플랫폼',
      collapsed: false,
      items: ['platforms/chzzk', 'platforms/chzzk-openapi', 'platforms/soop', 'platforms/toonation', 'platforms/weflab', 'platforms/youtube', 'platforms/twitch'],
    },
    { type: 'category', label: '가이드', collapsed: false, items: ['guides/publishing', 'guides/migration'] },
  ],
};

export default sidebars;
