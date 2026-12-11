# MLBB Items v1.10.0-rc.2

MLBB Items brings Mobile Legends equipment to **Teamfight Manager 2 v0.8.0** on Windows. Plan six-slot builds, adjust item stats and passives, and choose how junglers gear up in your career.

## In Teamfight Manager 2 v0.8.0

Career saves keep their Item Rules and jungle equipment mode when you switch between saves. In career matches, you can edit and save pins in **Tactics → Builds** after the draft with **Apply To All Players** selected.

Statistics puts Item Stats after Power, followed by Build Stats. Training follows saved item pins and shows the equipment each champion finished with. Immortality, Blood Wings, and flat and scaling penetration work on 0.8.0.

Open **Options → Competition → Item Purchases** to choose when champions can buy. **Fountain Only** follows the usual shop timing and is the default. **Buy Anywhere** lets champions buy and upgrade gear as soon as they can afford it, even during a fight. Your choice is saved with the career and applies from the next match.

Open **Purchase Timeline** in **Match Result** to see what each champion bought, when they bought it, and how much gold they spent. Filter by team or champion to follow a build. For a past set, open its replay from **Schedule** and choose **Purchase Timeline**.

![Build Stats in a career on 0.8.0](docs/screenshots/v080-build-stats.png)

![Equipment on both teams after a 5v5 Composition Test](docs/screenshots/v080-rc2-training-result.png)

## Install or update

1. Get `MLBB_Items_TFM2_0.8.0_v1.10.0-rc.2_Windows.zip` for this test build.
2. Close the game and back up your save and any MLBB Items presets you want to keep.
3. Move your old `mlbb_items` folder out of `mods`, then extract the ZIP so you have `mods/mlbb_items/mod.mod_info`.
4. Start the game, disable Riot Items, enable **MLBB Items**, and restart. If items are missing when you open a career, save it, return to the title screen, and load it again. The **Mods** column should show **Match**.

## Restored Legacy equipment

Great Sword and Wild Sword open a route into Evil Hunter. Spirit Wheel builds into Soul Scroll, and the two share a Soul Steal counter. With the original item icons from the Mobile Legends wiki, the update also restores Ancient Ghostatue, Wizard Boots, Boots of Tranquility, Disaster Truncheon, Iron Mask, and Courage Bulwark.

Search **Legacy** in Item Info or the build picker. Iron Mask’s assist gold requires a Support wearer. Wizard Boots and the mask line share one assist-gold cap. Both footwear choices can carry a jungle or roam blessing depending on the champion’s role.

![Restored Legacy equipment in Item Info with the Spirit Wheel passive and Soul Scroll recipe](docs/screenshots/v1.8-legacy-items.png)

## Choose a jungle mode

Open **Options → Competition → Jungle Equipment**. Your choice applies from the next match.

- **Classic Jungle** uses Hunter’s Knife and its upgrades, Star Shard, Raptor Machete, and Beast Killer. This is the default for existing careers and the mode used in multiplayer.
- **Boots + Retribution** gives junglers an automatic finishing hit against low-health neutral monsters once they buy Boots. Finish the boots and earn five monster kills, hero kills, or hero assists to unlock Retribution against heroes.

![Competition options with Boots + Retribution selected](docs/screenshots/jungle-equipment.png)

In **Tactics → Builds**, pick a jungler’s blessing, leave it on **Auto**, or choose **None**. Ice steals Movement Speed, Flame steals Attack and Ability Power, and Bloody drains health. Look for a blue snowflake, orange flame, or pink drop in the corner of the boot icon. Hover the boots during a match to see unlock progress and cooldown.

![Ice and Bloody badges on the junglers’ starter Boots](docs/screenshots/retribution-boots.png)

The badge carries over to upgraded boots.

![Wizard Boots showing the Flame Retribution badge and unlock progress during a match](docs/screenshots/v1.8-wizard-boots-retribution.png)

## Plan builds and check results

Pin up to six items per champion and role. Smart Builds fills open slots. **Force Jungle First** prioritizes the active jungle gear, while **Force Roam Boots First** prioritizes Support footwear. The **Build Planner** previews the first purchase and first completed item, flags skipped or moved pins, and lets you save alternate builds. Classic-only pins are available again when you switch back to Classic Jungle.

![Build Planner showing the first purchase, equipment search, and a Classic-only pin](docs/screenshots/jungle-pin-warning.png)

Open **Statistics → Build Stats** to see games, win rates, and pick rates by champion, role, and equipment slot. Filter by patch, item balance, or tier, or use **Match History** to look up recorded results from removed champions.

![Build Stats showing recorded match data by item slot](docs/screenshots/build-stats.png)

In **Training → 5v5 Composition Test → Tactics → Builds**, set up six slots and check the first purchase or any blocked pins before starting the test.

![Six-slot builds and first-purchase warnings in the Training editor](docs/screenshots/v1.8-training-builds.png)

## Browse and tune equipment

Open **Game Info → Item Info** for stats, passives, and recipes. Use **Legacy** to browse older equipment or check whether a jungle item requires Classic mode. Forged components give you alternate recipe routes. Mythical items have purple frames, and you can set how many a build can use under **Options → Competition → Item Rules**.

![Legacy filter in Item Info showing Hunter’s Knife and its upgrade paths](docs/screenshots/jungle-legacy-filter.png)

Open **Options → Competition → Item Patcher Settings** to adjust stats or edit supported passive values for your career. The **Passive Editor** shows a colored preview before you apply a change. During matches and replays, look for effects such as Sky Piercer’s strike, Thunder Belt’s ground crack, and Ice Queen Wand’s frost around the target’s feet.

![Passive Editor showing editable values and a colored preview](docs/screenshots/passive-editor.png)

![Lightning Truncheon in a match replay](docs/screenshots/match-effects.png)

## Credits

MLBB Items by Bl0rryFac3, based on shirograhm’s Riot Games Item Expansion Pack. Mobile Legends: Bang Bang equipment names and artwork belong to their respective rights holders.
