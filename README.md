# MLBB Items v1.12.0

MLBB Items brings Mobile Legends equipment to **Teamfight Manager 2 v0.8.0** on Windows. Plan six-slot builds, adjust item stats and passives, and choose how junglers gear up in your career.

> **Replay warning** — A saved replay can show different purchases, fights or even the wrong winner. Use the original Match Result for the winner. In a replay, open **Purchase Timeline → Original match** to see recorded purchases when available.

[Download for Windows](https://github.com/Bl0rryFac3/mlbb_items_tfm2/releases/download/v1.12.0/MLBB_Items_TFM2_0.8.0_v1.12.0_Windows.zip) · [Release notes and source](https://github.com/Bl0rryFac3/mlbb_items_tfm2/releases/tag/v1.12.0)

## Item balance

Open **Options → Competition → Item balance** between matches. Each career remembers its own settings.

- **TFM2 Balanced** keeps the previous balance, including your configuration and career patches. It's the default for existing careers.
- **MLBB Original** uses supported bonuses from the bundled MLBB data. Blade of Despair gives 160 attack, Holy Crystal gives 165 magic power and Guardian Helmet gives 1,800 HP.
- **Custom** lets you click Power, HP and Def to cycle from 50% to 200% in 25% steps. Power covers attack, magic power and adaptive attack. HP includes regeneration. Def covers both defenses.

MLBB Original has 183 usable bonuses across 90 items. TFM2 handles mana and flat movement speed differently, so those bonuses keep their TFM2 values. Prices, recipes and passive behavior stay the same. Mythical copies use the original base values for supported stats. Choose No Mythicals for the closest match to MLBB.

## Late-game swaps

Open **Options → Competition → Late-game swaps**. Champions need six finished items and enough gold to pay for the replacement after a 50% refund on the old item and its components. A champion can make one regular exchange per match. For example, Sniper can trade Blade of Despair for Radiant Armor against heavy magic damage.

- **Off** is the default.
- **Conservative** allows swaps at the fountain.
- **Adaptive** also allows swaps in the field with **Item Purchases → Buy Anywhere**.

### Replace boots

Turn on late-game swaps first. Then choose **Off**, **Marksmen only**, **Damage dealers** or **All champions**. Marksmen only uses the game's Range class. Damage dealers also includes Magician, Assassin and non-tank Melee champions.

A champion can sell one pair of finished boots in addition to the regular swap. The new item takes the boots slot. A marksman might buy Windtalker for movement and critical chance, Malefic Roar against armor or Sea Halberd against healing. Pinned equipment, Roam boots and Retribution boots stay protected. Boots replacement defaults to Off. All swaps are disabled in multiplayer.

## Check purchases

Open **Match Result → Purchase Timeline → Swaps only** to see what was sold, why the champion switched, the refund and how much gold they paid. In one match, Sniper sold Swift Boots for 160 G and paid 865 G for Sea Halberd after the refund.

Item Stats counts both exchanges. Build Stats shows the final six slots. A saved set keeps the item balance and boots rules used in that match.

## Purchase rules

Open **Options → Competition → Item Purchases** to choose when champions can buy. **Fountain Only** follows the game's usual shop rules and is the default. **Buy Anywhere** lets champions buy components and finish equipment away from base, including during fights. Your choice is saved with the career and takes effect from the next match.

## Install or update

1. Download `MLBB_Items_TFM2_0.8.0_v1.12.0_Windows.zip` from the release page.
2. Close the game and back up your save and any MLBB Items presets you want to keep.
3. Move your old `mlbb_items` folder out of `mods`, then extract the ZIP so you have `mods/mlbb_items/mod.mod_info`.
4. Start the game, disable Riot Items, enable **MLBB Items**, and restart. If items are missing when you open a career, save it, return to the title screen, and load it again. The **Mods** column should show **Match**.

## Restored Legacy equipment

Great Sword and Wild Sword open a route into Evil Hunter. Spirit Wheel builds into Soul Scroll, and the two share a Soul Steal counter. With the original item icons from the Mobile Legends wiki, the update also restores Ancient Ghostatue, Wizard Boots, Boots of Tranquility, Disaster Truncheon, Iron Mask, and Courage Bulwark.

Search **Legacy** in Item Info or the build picker. Iron Mask’s assist gold requires a Support wearer. Wizard Boots and the mask line share one assist-gold cap. Both footwear choices can carry a jungle or roam blessing depending on the champion’s role.

## Choose a jungle mode

Open **Options → Competition → Jungle Equipment**. Your choice applies from the next match.

- **Classic Jungle** uses Hunter’s Knife and its upgrades, Star Shard, Raptor Machete, and Beast Killer. This is the default for existing careers and the mode used in multiplayer.
- **Boots + Retribution** gives junglers an automatic finishing hit against low-health neutral monsters once they buy Boots. Finish the boots and earn five monster kills, hero kills, or hero assists to unlock Retribution against heroes.

In **Tactics → Builds**, pick a jungler’s blessing, leave it on **Auto**, or choose **None**. Ice steals Movement Speed, Flame steals Attack and Ability Power, and Bloody drains health. Look for a blue snowflake, orange flame, or pink drop in the corner of the boot icon. Hover the boots during a match to see unlock progress and cooldown.

The badge carries over to upgraded boots.

## Plan builds and check results

Pin up to six items per champion and role. Smart Builds fills open slots. **Force Jungle First** prioritizes the active jungle gear, while **Force Roam Boots First** prioritizes Support footwear. The **Build Planner** previews the first purchase and first completed item, flags skipped or moved pins, and lets you save alternate builds. Classic-only pins are available again when you switch back to Classic Jungle.

In career matches, save post-draft pins in **Tactics → Builds** before starting the match. Choose **Apply To All Players** to apply the saved builds to champions on both teams.

Open **Statistics → Build Stats** to see games, win rates, and pick rates by champion, role, and equipment slot. Filter by patch, item balance, or tier, or use **Match History** to look up recorded results from removed champions.

In **Training → 5v5 Composition Test → Tactics → Builds**, set up six slots and check the first purchase or any blocked pins before starting the test.

## Browse and tune equipment

Open **Game Info → Item Info** for stats, passives, and recipes. Use **Legacy** to browse older equipment or check whether a jungle item requires Classic mode. Forged components give you alternate recipe routes. Mythical items have purple frames, and you can set how many a build can use under **Options → Competition → Item Rules**.

Open **Options → Competition → Item Patcher Settings** to adjust stats or edit supported passive values for your career. The **Passive Editor** shows a colored preview before you apply a change. During matches and replays, look for effects such as Sky Piercer’s strike, Thunder Belt’s ground crack, and Ice Queen Wand’s frost around the target’s feet.

## Credits

MLBB Items by Bl0rryFac3, based on shirograhm’s Riot Games Item Expansion Pack. Mobile Legends: Bang Bang equipment names and artwork belong to their respective rights holders.
