import type { SidebarsConfig } from '@docusaurus/plugin-content-docs';

const sidebars: SidebarsConfig = {
  docs: [
    'intro',
    { type: 'category', label: 'Getting started', collapsed: false, items: ['getting-started/installation', 'getting-started/quick-start'] },
    { type: 'category', label: 'Concepts', collapsed: false, items: ['concepts/events', 'concepts/reliability', 'concepts/errors', 'concepts/secrets'] },
    {
      type: 'category',
      label: 'Platforms',
      collapsed: false,
      items: ['platforms/chzzk', 'platforms/chzzk-openapi', 'platforms/cime', 'platforms/soop', 'platforms/toonation', 'platforms/weflab', 'platforms/youtube', 'platforms/twitch'],
    },
    { type: 'category', label: 'Guides', collapsed: false, items: ['guides/comparison', 'guides/migration'] },
  ],
};

export default sidebars;
