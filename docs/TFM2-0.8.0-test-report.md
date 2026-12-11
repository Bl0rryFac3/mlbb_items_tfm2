# Teamfight Manager 2 v0.8.0 test report

Compared MLBB Items v1.8.0 against Shiro’s Riot Items tags 1.1.0 and 1.1.1. The supplied Windows executable displayed 0.8.0 under Wine. Its SHA-256 is `7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794`. This candidate uses Stable SDK ABI 13. The Full Source archive includes the stable crate from BoDUD/TFM2-League-Heroes commit `39dfdaafce56f25691f5105b544a4d4d72496595`. See BUILD.md for the compiler and legacy SDK. The first table records RC1. The RC2 results follow the diagnostics below.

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

## Training purchase follow-up

The first purchase-path revision sent confirmed Training matches through the existing pin resolver for both teams. In a v0.8.0 quick simulation, none of the ten final inventories repeated the same Mythical key. Several later pins landed, including Mythical Disaster Truncheon for Ice Mage and Mythical Soul Scroll for Magic Knight. The fixture changed the order of a few champions from the prior run, so the outcomes are evidence for this lineup only. Initial targets still missed the first pins. For example, Magic Knight finished with Mythical Berserker’s Fury first despite the Disaster Truncheon pin.

![Quick Simulation after applying later saved pins and replacing automatic duplicates](screenshots/v080-followup-pins-result.png)

ABI 13 has no documented lethal-hit interception or handles for monitoring an individual shield. Riot Items’ Guardian Angel uses an undying buff and checks for one HP, which fails MLBB Immortality’s existing rule that naturally reaching one HP should leave its cooldown available. The item attack callback does not supply the complete host mitigation context for flat and target-scaled penetration.

A second revision recognized the complete Composition Test lineup during spawn. The matching 5v5 quick simulation started in Retribution at tick zero. Both junglers bought Boots on the first tick, then upgraded to their configured Wizard Boots and Boots of Tranquility. Ice Mage and Magic Knight bought their opposite Soul Scroll and Disaster Truncheon pins in the requested order. Cavalry bought the first five pinned items and ended with a component in slot six. No final inventory repeated a Mythical key. The result screen and replay both opened. Checks for other pin combinations, forced-role rule interactions, and the three passive regressions are still open.

![Training results with saved first-slot and later pins applied](screenshots/v080-startup-pins-result.png)


## Combat SDK diagnostic

A disposable 0.8.0 Training fixture queued typed damage and then read the outcome on later ticks. In this runtime, the item’s incoming damage callback received the resolved damage amount while the entity still exposed pre-hit HP and shield. For example, a physical callback saw 42 damage at 300 HP and the next snapshot showed 258 HP. With two shields totaling 80, the callback saw 55 damage and the next snapshot showed 25 shield HP. The SDK readback exposed the combined value.

An isolated Immortality prototype used this callback with the SDK's undying buff. At tick 200, a forced 286-damage hit at 100 HP activated stasis. At tick 350 the prototype reported successful HP and shield recovery. This diagnostic build also logged natural activations. The changes are in a local test worktree. Blood Wings and item penetration still need complete compatible implementations and live regression checks.

The first calibrated boundary run left the carrier alive and targetable at 1 HP after taking 99 damage, then lost the carrier on the following lethal hit when the timed guard was absent. A follow-up prototype refreshed the same buff in place through the SDK. Mythical Immortality stayed ready and Cavalry was targetable after the 99-damage packet at tick 182. The 100-damage packet at tick 195 triggered stasis at 100 HP. Recovery occurred at tick 345, 150 ticks after activation. At tick 353 Cavalry was targetable with 212 HP and 75 shield HP. Both damage amounts were calibrated by the diagnostic build.

Training Quick Simulation completed after 29,784 ticks. Watch Replay opened from the result and reproduced both calibrated hit outcomes. The test used a disposable career, a pinned Mythical Immortality and extra gold to buy it early. It did not measure a performance change.

With No Mythicals selected, Cavalry bought Base Immortality and reproduced the two calibrated outcomes and recovery values. During the resulting cooldown, a shield-bypassing attack at 50 HP and 250 shield removed the champion from the simulation without a second revive. That Quick Simulation finished after 55,906 ticks. A shield-bypassing lethal hit while the item is ready, cooldown expiry, item removal, and normal career combat still require live regression coverage.

The clean DLL also completed a fresh Training simulation with the combat fixture removed. The run logged a natural lethal hit at 122 HP, followed by Immortality stasis and successful HP and shield recovery 150 ticks later. Those were ordinary game-generated combat events in Training. No fixture damage, healing, or starting gold was applied.

The Blood Wings check established that the SDK can read combined shield HP and add a new layer. The 0.8.0 SDK cannot address the individual Guard layer for decay, recharge, or removal through those methods. Clearing shields would also clear allied and skill shields. The penetration diagnostic confirmed editable outgoing and resolved incoming damage callbacks. Neither provides the complete per-packet armor or magic-resist mitigation context required to verify the original flat and target-scaled bonuses.

A follow-up compared queued 100-point attacks in Training against the same 161 armor and 115 magic resistance. With no diagnostic buff, physical damage removed 46 HP and magic damage removed 56 HP. With a native 50% penetration buff on the attacker, the hits removed 67 and 77 HP respectively. The public buff readback exposed those configured percentages. These values verify that the game's percentage fields work on 0.8.0. They do not verify the mod's flat or target-scaled penetration.

## RC2 five-fix run

The 0.8.0 port now uses the game's updated damage resolver and shield layer layout. The integration checks the executable signatures before enabling those paths. The shield is created through the SDK, and Guard recharge modifies only the layer identified as its own.

| Check | Observed in Training under Wine |
|---|---|
| Saved pins | Eight specified build sequences matched their final inventories, including both junglers' boot upgrades and the reversed Soul Scroll and Disaster Truncheon order for the two mids. |
| Duplicate Mythicals | None of the ten final inventories repeated a Mythical key. |
| Immortality | Base Immortality entered stasis after a lethal hit at 100 HP. The champion later returned with 212 HP and a 75-point shield. The earlier calibrated run covered the one-HP boundary, cooldown and Mythical version. |
| Blood Wings | The initial Guard was 330. A separate 70-point shield raised the total to 400 and expired normally. After Guard took 124 damage, its own layer recharged from 206 to 330 with the separate 70-point shield still present. Breaking Guard granted 50% movement speed briefly. The recharged Mythical version showed 435 shield HP and the 10% shielded movement bonus. |
| Flat and scaling penetration | In controlled hits, Hunter Strike increased physical damage from 130 to 136 and Genius Wand increased magic damage from 152 to 157. Malefic Roar increased physical damage from 130 to 172 and Divine Glaive increased magic damage from 152 to 213. Against higher defenses with 50% native penetration already active, both scaling effects still raised the damage and matched the observed HP loss. |

The run used a disposable career and granted starting gold to buy the pinned items early. Quick Simulation ended after 27,201 ticks. A separate run with the fixture disabled also reached the Training result screen. These checks cover the five requested fixes. Multiplayer, long-term career play, and performance against the previous release remain outside this test.

![RC2 results after testing the five fixes in Composition Test](screenshots/v080-rc2-training-result.png)
