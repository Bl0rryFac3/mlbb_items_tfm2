# MLBB Items v1.14.0

MLBB Items brings Mobile Legends equipment to **Teamfight Manager 2 v0.8.0** on Windows. Plan six-slot builds, adjust item stats and passives, and choose how junglers gear up in your career.

> **If you use MLBB Heroes**
>
> Watching a match and simulating it in the background can give you different fights, purchases or even a different winner. This can affect the actual match. Back up your save before updating.

> **Replay warning**
>
> Saved replays can also show the wrong purchases, fights or winner. Go by the original Match Result. To check what was bought, open **Purchase Timeline → Original match** in the replay.

## What's new in v1.14.0

- **Smart Builds** now takes the champion, lane and both teams into account. Johnson can still build defense in gold lane. Layla can keep Haas’s Claws and Berserker’s Fury when she roams. Pinned items and purchases you make in Control still take priority.
- **Item Impact Report** shows what your items did during a match. Check who revived with Immortality, how much damage an item dealt or how much defense Thunder Belt added.
- **Item Info** lets you compare equipment, save favorites and find items from your last watched match. Search also suggests close matches.
- **Item VFX** lets you cut down on the effects you see during fights.
- Fixed a case where the first match of a new Manager career could start with different amounts of gold depending on whether you watched or simulated it.

## Install or update

1. Download `MLBB_Items_TFM2_0.8.0_v1.14.0_Windows.zip` from Releases.
2. Close the game. Back up your save and presets, then move the old `mlbb_items` folder out of `mods`.
3. Extract the ZIP so you have `mods/mlbb_items/mod.mod_info`.
4. Disable Riot Items, enable **MLBB Items** and restart the game. Check that the **Mods** column shows **Match** before loading your career.

MLBB Heroes is optional. Buy Anywhere is already included in the shop settings. Leave the separate Buy Anywhere mod disabled.

## Item balance

Open **Options → Competition → Item balance** between matches. Each career remembers its own settings.

- **TFM2 Balanced** keeps the previous balance, including your configuration and career patches. It's the default for existing careers.
- **MLBB Original** uses supported bonuses from the bundled MLBB data. Blade of Despair gives 160 attack, Holy Crystal gives 165 magic power and Guardian Helmet gives 1,800 HP.
- **Custom** lets you click Power, HP and Def to cycle from 50% to 200% in 25% steps. Power covers attack, magic power and adaptive attack. HP includes regeneration. Def covers both defenses.

### Item fixes in v1.13.0

Fixed the way **MLBB Original** scales all 62 Mythical upgrades. Upgrading adds 15% to supported stats and 5 extra haste. The 15% bonus applies to attack, ability power, Adaptive Attack, HP, HP regeneration, armor, magic resistance and attack speed. The game rounds each value to a whole number.

For example, Genius Wand gives 75 ability power. Mythical Genius Wand gives 86 ability power and 5 haste. Both give 10 magic penetration.

- Fixed physical penetration, magic penetration, lifesteal and spell vamp in **MLBB Original**. Lifesteal and spell vamp now count each eligible hit once, even when several items register it.
- **Game Info → Item Info** shows the stats for your current balance settings. Items with Adaptive Attack show both bonuses. In MLBB Original, Sky Piercer gives 60 ability power if ability power is higher than attack. Otherwise it gives 36 attack.
- **Necklace of Durance** and its Mythical upgrade are back under Legacy. Leveling up restores 20% of the wearer's max HP over two seconds.

Some passives and Legacy items use TFM2 values. Mana and flat movement speed work differently in TFM2. Choose **No Mythicals** under **Options → Competition → Item Rules** for ordinary equipment only.

## Item combinations

**Smart Builds** fills the slots you leave open in **Tactics → Builds**. It can now pick a second anti-heal item when the champion benefits from both items.

- Tanks that scale with ability power can pair **Dominance Ice** with **Glowing Wand**. Tanks that scale with attack can pair it with **Sea Halberd**. Hybrid tanks can use either pairing.
- Hybrid champions can take **Glowing Wand** and **Sea Halberd** together. Lifebane still reduces healing and new shields only once, even with two anti-heal items.
- Supports can build **Fleeting Time** or **Winter Crown**. Smart Builds can suggest **Flask of the Oasis** in any lane if the champion can heal or shield an ally. A self-heal or self-shield alone doesn't qualify.
- Smart Builds skips **Twilight Armor** and **Mythical Twilight Armor**. Old saves keep their purchase history. If an older preset pins either item, the game fills that slot automatically.

You can pin **Wind of Nature** and **Winter Crown** together. Each waits for the other's protection to end. Smart Builds still picks at most one of the two on its own.

## Passive fixes

- **Golden Staff** converts crit chance from equipment using your current balance settings. Smart Builds accounts for the extra attack speed and avoids pairing Golden Staff with Berserker's Fury.
- **Sea Halberd** checks whether the target has more bonus HP from equipment than the wearer.
- **Starlium Scythe** and **Calamity Reaper** share one bonus hit and cooldown. The higher tier takes priority. If both are the same tier, the earlier slot wins. Endless Battle works separately.

Three items now use the champion's main class to work out their bonuses. Changing lanes won't change the bonus.

- **War Axe** gives marksmen, mages and supports half the attack per stack and half the true damage at full stacks.
- **Thunder Belt** gives marksmen, mages and assassins one defense gain for every two qualifying hits.
- **Rose Gold Meteor** uses attack from equipment for Dragon Scale. Fighters get the full defense bonus. Other classes get half.

## Boots, roam and potions

Open **Options → Competition → Shop and equipment** between matches. **Modern boots**, **Modern roam** and **Potions** start off in existing careers. You can turn each one on separately.

### Modern boots

**Rapid Boots** and **Ancient Ghostatue** work together with Modern boots on. Rapid Boots keeps its movement speed in combat. Ancient Ghostatue gives its own speed boost out of combat. The one-pair limit on boots still applies.

In **Boots + Retribution**, junglers can cast on heroes at five credits even with basic boots. At 15 credits, wearing boots grants 5 attack, 5 ability power and 50 HP. Selling boots pauses the blessing and keeps your credits and cooldown.

Ice, Flame and Bloody Retribution each have their own effect on the target. The boots badge still shows when the spell is ready.

### Modern roam

The blessing unlocks at 60 earned roam gold by default.

- **Dire Hit** builds Force as you move. At 20 or more stacks, hitting a hero spends the stacks to deal true damage.
- **Encourage** gives nearby allies 20 armor and 20 magic resistance.
- **Favor** heals an injured ally for 400 HP.
- **Conceal** gives 40% movement speed for up to five seconds.

### Potions

After finishing all six items, champions can spend 480 G on a two-minute potion. Shop rules still apply and gear swaps come first. Only one potion can be active at a time. It doesn't take up a slot.

- **Power** gives 14 attack and 15% basic attack lifesteal. Look for red embers.
- **Magic** gives 17 ability power and 10 haste. Look for blue stars.
- **Rock** gives 250 HP and 5% damage reduction. Look for green stones.

The timer on the last item keeps running while the champion is dead. If there's time left on respawn, the effect carries over. You can check the payment in **Purchase Timeline**.

## Late-game swaps

Open **Options → Competition → Late-game swaps**. Champions need six finished items and enough gold to pay for the replacement after a 50% refund on the old item and its components. A champion can make one regular exchange per match. For example, Sniper can trade Blade of Despair for Radiant Armor against heavy magic damage.

- **Off** is the default.
- **Conservative** allows swaps at the fountain.
- **Adaptive** also allows swaps in the field with **Shop and equipment → Buy Anywhere**.

If a champion already has **Malefic Gun**, a late swap can add **Malefic Roar** when at least three enemies have 75 armor or more each. Without the Gun, two enemies are enough. Armor Buster applies once.

Late swaps now count **Necklace of Durance** and **Evil Hunter** as anti-heal items. A champion who owns either one won't spend a swap just to get anti-heal again.

### Replace boots

Turn on late-game swaps first. Then choose **Off**, **Marksmen only**, **Damage dealers** or **All champions**. Marksmen only uses the game's Range class. Damage dealers also includes Magician, Assassin and non-tank Melee champions.

A champion can sell one pair of finished boots in addition to the regular swap. The new item takes the boots slot. A marksman might buy Windtalker for movement and critical chance, Malefic Roar against armor or Sea Halberd against healing. Pinned equipment, Roam boots and Retribution boots stay protected. Boots replacement defaults to Off. All swaps are disabled in multiplayer.

## Purchases and item effects

Open **Match Result → Purchase Timeline → Item Impact**. Filter by team or champion. Upgrading an item keeps its effects in the same total. For anti-heal, the report counts hits on champions. It doesn’t estimate how much healing was prevented. Older matches can still show purchases without an impact report.

Open **Match Result → Purchase Timeline → Swaps only** to see what was sold, why the champion switched, the refund and how much gold they paid. In one match, Sniper sold Swift Boots for 160 G and paid 865 G for Sea Halberd after the refund.

Item Stats counts both exchanges. Build Stats shows the final six slots. A saved set keeps the item balance and boots rules used in that match.

## Purchase rules

Open **Options → Competition → Shop and equipment** to choose when champions can buy. **Fountain Only** follows the game's usual shop rules and is the default. **Buy Anywhere** lets champions buy components and finish equipment away from base, including during fights. Your choice is saved with the career and takes effect from the next match.

## Restored Legacy equipment

Great Sword and Wild Sword build into Evil Hunter. Spirit Wheel builds into Soul Scroll, and the two share a Soul Steal counter. You can also find Ancient Ghostatue, Wizard Boots, Boots of Tranquility, Disaster Truncheon, Iron Mask, Courage Bulwark and Necklace of Durance here. The original Legacy item icons come from the Mobile Legends wiki.

Search **Legacy** in Item Info or the build picker. Iron Mask’s assist gold requires a Support wearer. Wizard Boots and the mask line share one assist-gold cap. Both footwear choices can carry a jungle or roam blessing depending on the champion’s role.

## Choose a jungle mode

Open **Options → Competition → Jungle Equipment**. Your choice applies from the next match.

- **Classic Jungle** uses Hunter’s Knife and its upgrades, Star Shard, Raptor Machete, and Beast Killer. This is the default for existing careers and the mode used in multiplayer.
- **Boots + Retribution** gives junglers an automatic finishing hit against low-health neutral monsters once they buy Boots. With Modern boots off, finish the boots and earn five monster kills, hero kills, or hero assists to unlock Retribution against heroes.

In **Tactics → Builds**, pick a jungler’s blessing, leave it on **Auto**, or choose **None**. Ice steals Movement Speed, Flame steals Attack and Ability Power, and Bloody drains health. Look for a blue snowflake, orange flame, or pink drop in the corner of the boot icon. Hover the boots during a match to see unlock progress and cooldown.

The badge carries over to upgraded boots.

## Plan builds and check results

Pin up to six items per champion and role. Smart Builds fills open slots in solo career games. A roamer who heals allies can prioritize Flask of the Oasis. Thamuz can still pick up War Axe and Corrosion Scythe when he roams. The game still decides who plays each lane. **Force Jungle First** prioritizes the active jungle gear, while **Force Roam Boots First** prioritizes Support footwear. The **Build Planner** previews the first purchase and first completed item, flags skipped or moved pins, and lets you save alternate builds. Classic-only pins are available again when you switch back to Classic Jungle.

In career matches, save post-draft pins in **Tactics → Builds** before starting the match. Choose **Apply To All Players** to apply the saved builds to champions on both teams.

Open **Statistics → Build Stats** to see games, win rates, and pick rates by champion, role, and equipment slot. Filter by patch, item balance, or tier, or use **Match History** to look up recorded results from removed champions.

In **Training → 5v5 Composition Test → Tactics → Builds**, set up six slots and check the first purchase or any blocked pins before starting the test.

## Browse and tune equipment

In **Game Info → Item Info**, click **Compare** on an item and hover over another one. The comparison uses your current stats and the gold cost of each purchase step. Click **Unpin** when you’re done.

**Favorites** uses the same list as Build Planner. **Recent** shows equipment bought in the last match you watched this session. You can click **Favorite** or **Compare** straight after typing. Both Item Info and Build Planner point out shared passives on certain pairs. You can still equip them together.

Set **Item VFX** under **Options → Competition**. **High** keeps all effects. **Medium** cuts back on frequent hits. **Low** hides more bursts while keeping key defensive and execution effects. This setting only changes what you see and saves on this computer.

Search for a name to see matching items together. If you miss a letter, check the suggestions. **Clear** brings back the full tier list. Use **Legacy** to browse older equipment or check whether a jungle item requires Classic mode. Forged components give you alternate recipe routes. Mythical items have purple frames, and you can set how many a build can use under **Options → Competition → Item Rules**.

Open **Options → Competition → Item Patcher Settings** to adjust stats or edit supported passive values for your career. The two switches at the top are saved separately in each career.

- **Automatic Item Patches** controls scheduled item balance changes. Turn it off to keep the current values and use only manual patches. Turning it back on can apply a due patch right away. Patch Frequency keeps its setting.
- **Item Patch Notes** controls announcements for scheduled and manual item patches. To hide the notes and keep the balance changes, leave **Automatic Item Patches** on and turn **Item Patch Notes** off. Existing messages and other game news stay put.

Until you change Automatic Item Patches in a career, it uses the `automatic` value from `config-autopatch.json` or the default of On. Changing the switch only affects that career. The separate `enabled` setting still controls the entire patch system.

The **Passive Editor** shows a colored preview before you apply a change. During matches and replays, look for effects such as Sky Piercer’s strike, Thunder Belt’s ground crack, and Ice Queen Wand’s frost around the target’s feet.

## Credits

MLBB Items by Bl0rryFac3, based on shirograhm’s Riot Games Item Expansion Pack. Mobile Legends: Bang Bang equipment names and artwork belong to their respective rights holders.
