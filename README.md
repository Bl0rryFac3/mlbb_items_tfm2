# MLBB Items v1.11.0

MLBB Items brings Mobile Legends equipment to **Teamfight Manager 2 v0.8.0** on Windows. Plan six-slot builds, adjust item stats and passives, and choose how junglers gear up in your career.

[Download for Windows](https://github.com/Bl0rryFac3/mlbb_items_tfm2/releases/download/v1.11.0/MLBB_Items_TFM2_0.8.0_v1.11.0_Windows.zip) · [Release notes and source](https://github.com/Bl0rryFac3/mlbb_items_tfm2/releases/tag/v1.11.0)

> **Known replay issue** — A saved replay can show different purchases, fights or even the wrong winner. Use the original Match Result for the winner. In a replay, **Purchase Timeline · Original match** shows the recorded purchases when available.

## New in v1.11.0 · Late-game swaps

A champion with six finished items can trade one of them to counter the other team. For example, Sniper can sell Blade of Despair for Radiant Armor against heavy magic damage. Champions can also respond to healing, armor and magic resistance. A swap requires enough gold to cover the difference and keeps the same equipment tier.

Open **Options → Competition → Late-game swaps**. Each career remembers its setting from the next match. Swaps are disabled in multiplayer.

- **Off** is the default. Completed builds stay as planned.
- **Conservative** allows one swap per champion per match at the fountain.
- **Adaptive** also allows that swap in the field when **Item Purchases → Buy Anywhere** is enabled.

The refund is half the gold invested in the old item and its components, rounded down. Pins, boots and role gear are protected. A full build can finish a match without making a swap.

![Adaptive swaps and Buy Anywhere selected in Competition options](docs/screenshots/late-game-swaps.png)

## Follow the gold

Open **Match Result → Purchase Timeline → Swaps only** to see the item sold, replacement, reason, refund and net cost. You can combine this with the team and champion filters.

In the match below, Sniper sold Blade of Despair for 667 G and bought Radiant Armor for 1,020 G. The swap cost **353 G**. On the other side, Priestess paid **185 G** after the refund to switch to Divine Glaive.

![Two swaps cost 538 G after 1,467 G in refunds](docs/screenshots/swap-receipts.png)

To check an earlier set, open **Schedule**, choose its replay and select **Purchase Timeline**. Look for **Original match** in the title. Item Stats and Build Stats now credit the team with the surviving Nexus, including teams that lost the kill count. Previously recorded wins remain unchanged.

![The original two purchases and refunds shown over a saved replay](docs/screenshots/original-match-swaps.png)

## Purchase rules

Open **Options → Competition → Item Purchases** to choose when champions can buy. **Fountain Only** follows the game's usual shop rules and is the default. **Buy Anywhere** lets champions buy components and finish equipment away from base, including during fights. Your choice is saved with the career and takes effect from the next match.

## Install or update

1. Download `MLBB_Items_TFM2_0.8.0_v1.11.0_Windows.zip` from the release page.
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

In career matches, save post-draft pins in **Tactics → Builds** before starting the match. Choose **Apply To All Players** to apply the saved builds to champions on both teams.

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
