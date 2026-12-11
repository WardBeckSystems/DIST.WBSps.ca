/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * SONIC, the distortion module (user, 2026-12-09: "another effect called Sonic. This is a distortion plugin that has
 * one knob called Magic that just takes the signal and distorts it and mixes in the distortion"; "this module to be
 * DIST.WBSps.ca"). One big red MAGIC knob: how hard the signal is driven and how much of the distortion is mixed in
 * beside the clean signal (0: untouched). The amber lamp glows as hot as the distortion mixed in; the red IN key at
 * the foot. The DSP is Ward-Beck-Plugin-Core inserts/src/sonic.rs (the TAP, the plugins and the page alike).
 */

import type { InsertFace, Panel } from '../../src/modules/insert-rack';

const W = 55.49, C = W / 2;

const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'knob', key: 'magic', label: 'MAGIC', at: [C, 150], d: 30, barrel: true, cap: 'red', min: 0, max: 1, step: 0.01, ticks: 11,
      fmt: (v) => `${Math.round(v * 100)} %`, scale: [[0, '0'], [0.5, '5'], [1, '10']] },
    { kind: 'text', at: [C, 122], s: 'MAGIC', size: 3 },
    { kind: 'led', label: 'HEAT (the distortion mixed in)', at: [C, 90], colour: 'amber', meter: 'on', when: ['insert'], size: 6 },
    // a piece of masking tape; IN beside its key, a little lower (user, 2026-12-10)
    { kind: 'html', key: 'tape', at: [C, 64], w: 44 },
    { kind: 'push', key: 'insert', label: 'IN', at: [C, 42], d: 9, colour: 'red' },
    { kind: 'text', at: [C + 9, 38], s: 'IN', size: 2.4 },
  ],
};

export const SONIC: InsertFace = { id: 'SONIC', label: 'DISTORTION', groups: [], panel: PANEL };
