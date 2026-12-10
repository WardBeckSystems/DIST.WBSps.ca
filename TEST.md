# Test: SONIC

The SONIC distortion module: one knob, MAGIC.

## Automated

From the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs DIST.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists:

- links: every link in this repo's Markdown and HTML resolves, files tracked by git, `#anchors` on their headings
- browser: the XTM built and opened headless, EFFECTS → REVERB pressed: SONIC shown; no part spilling out of a module, no script error
- api (when the Tap answers on :8467, GET only): `/api/racks` answers 200 JSON with the listed keys

Exit 0: every part passed or was skipped. A failure says why under the summary table; the screenshot is in the scratch folder.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open EFFECTS → REVERB; SONIC is on the rack's second page.
2. Pick a router input on its RECEIVER. At MAGIC 0 the audio is untouched (IN and OUT bars match).
3. Turn MAGIC up: the distortion is mixed in beside the clean signal; the level holds.
4. The plugin: `python3 tools/build_plugins.py SONIC` in WBSps.ca builds it and loads it in REAPER (see plugin/MANUAL.md).

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks every Markdown link on each push, pull request and weekly
(two at a time; a 429 counts as fine). Outside links from here: add `--external` to the command above.
