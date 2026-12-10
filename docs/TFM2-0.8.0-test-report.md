# Teamfight Manager 2 v0.8.0 test report

Compared MLBB Items v1.8.0 against Shiro’s Riot Items tags 1.1.0 and 1.1.1. The supplied Windows executable displayed 0.8.0 under Wine. Its SHA-256 is `7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794`. This candidate uses Stable SDK ABI 13. The Full Source archive includes the stable crate from BoDUD/TFM2-League-Heroes commit `39dfdaafce56f25691f5105b544a4d4d72496595`. See BUILD.md for the compiler and legacy SDK.

| Area | Change and evidence | Remaining check |
|---|---|---|
| Vanilla equipment | Adopted upstream's catalog filter for the 30 classic entries and 12 stock data items. The MLBB setup uses its own keys and recipes. All ten champions in one controlled 5v5 Training result finished with MLBB equipment. | An attempted stock purchase, saved vanilla pin reconciliation, and all ordinary career shop paths still need live checks. |
| Smart Builds | Adapted upstream's selection change to score slots 5 and 6 with the MLBB eligibility rules. Shortened the boots labels. | The controlled match ended with two or three items per champion. Some completed duplicate Mythicals. Six purchased slots, manual pins and Boots versus No Boots did not pass end-to-end verification. |
| Training | Opened the six-slot editor, ran Quick Simulation and opened Watch Replay. The recorder saw 23,353 ticks on seed 1770312600003. It recorded Courage Bulwark and subsequent defensive component purchases. | The game reported Unknown as the origin. The fixture ran in Classic while background career matches used Retribution. The intended pin routes could not be verified. The 0.7.4 Training route is disabled. |
| Statistics and layouts | Updated Power, Item Stats, Build Stats, Match Result, Tactics and Training layouts. Opened Power, Item Stats and populated Build Stats on the copied career. | Still need the normal career Match Result, both themes and a crowded Planned Builds panel. |
| Save compatibility | After the game's mod-version warning, the copied 0.7.4 career opened and its historical statistics were readable. Save readiness and generation now guard settings refreshes. | The fixture identified its saved mod as 1.8.0-rc.1. A final-v1.8.0 career, a fresh career and a two-career round trip with different patches and pins remain unverified. |
| Multiplayer | Messages are scoped to this mod version. Removed numeric item indices from the cross-client protocol. | Lobby admission is unverified. Only a single local game instance was available for the match test. |
| Legacy and role gear | Catalog checks cover all 11 restored items and the existing Mythical upgrades. Background career simulations logged Courage Bulwark assist gold and Soul Scroll stack events. | Need all 11 individual purchase routes, Spirit Wheel upgrade carryover, healing with and without Oracle, Retribution and Roam badges, Planner and Item Patcher checks on 0.8.0. |
| Passives | Kept MLBB item families, with no Riot-only item changes. The old lethal-hit, shield-layer and penetration integrations lack verified 0.8.0 replacements and are disabled. | Immortality, Blood Wings and penetration are release blockers. Overlapping auras and tooltip parity still need live checks. |
| Performance | The controlled quick simulation took about 19 seconds in this Wine environment. | A single timing has no comparison baseline. |

The screenshots below were captured from the supplied game. The quick simulation was a Training fixture. Other screenshots elsewhere in the README may illustrate the earlier game version.

![Power ranking](screenshots/v080-power.png)

![Training Tactics](screenshots/v080-training-builds.png)

![Quick simulation result](screenshots/v080-training-result.png)

## Follow-up branch

The first rerun reproduced the Training failure. The editor showed Boots + Retribution and saved item pins, while the simulation ran in Classic and ignored the pins. A second build checked the selected lineup on the first simulation tick. The start callback's player list was empty, and the first tick supplied all ten selected champion IDs. The subsequent replay of that same fixture reported Training and Retribution.

The second quick simulation finished after 48,165 ticks. Seven of its ten inventories filled all six slots, with MLBB items in every occupied slot. Duplicate Mythicals and missed pins persisted, including on both junglers. This verifies six-slot capacity and replay mode selection. Smart Builds selection, first-purchase behavior and the Retribution badges still need live verification. Timing varies with match length, and these runs do not establish a performance change.

![Six-slot inventories in the follow-up Training result](screenshots/v080-followup-training-result.png)

Item Info also showed overlapping native and mod details on Spirit Wheel. The follow-up changes the visibility of the underlying native details while the recipe pane is open.

![Spirit Wheel showing overlap before the Item Info fix](screenshots/v080-followup-overlap.png)

The first UI fix removed the duplicate layers for Berserker’s Fury and Spirit Wheel in Wine. It also hid the native icon, tier and price. The next build displayed Spirit Wheel’s icon, Tier 1, 175 G, colored Soul Steal text and Soul Scroll recipe together in Wine.

![Spirit Wheel after removing the duplicate native details and restoring its metadata](screenshots/v080-followup-item-info.png)

Build Stats showed Demon’s historical purchases through slot six, including Ancient Ghostatue in two games. Build Planner opened from that champion and accepted Ancient Ghostatue into the draft, displaying its estimated cost range and the first completed item. This exercised the draft editor and did not establish that the shop follows its pins.

![A Legacy item selected in Build Planner on 0.8.0](screenshots/v080-followup-planner.png)
