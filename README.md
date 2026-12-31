# MLBB Items v1.14.1

Adds Mobile Legends equipment to **Teamfight Manager 2 v0.8.1** on Windows. If you're still on v0.8.0, use MLBB Items v1.14.0.

## Install or update

1. Close the game and back up your save and build presets.
2. Download `MLBB_Items_TFM2_0.8.1_v1.14.1_Windows.zip` from Releases. If you're updating, move the old `mlbb_items` folder out of `mods` first.
3. Extract the ZIP into `mods`. You should have `mods/mlbb_items/mod.mod_info`.
4. To keep your builds and favorites, copy over `item-builds.json` and `build-library.json` if they’re in your old folder.
5. Disable Riot Items and the standalone Buy Anywhere mod. MLBB Items has its own Buy Anywhere setting.
6. Enable **MLBB Items**, restart the game and check that the **Mods** column says **Match** when you load your save.

> **If you use MLBB Heroes**
>
> With MLBB Heroes 1.1.283, the match you watch can have different fights, purchases or even a different winner from the background simulation. This can happen in a live career match, even with Heroes running on its own.

> **Replay warning**
>
> Saved replays can show the wrong purchases, fights or winner. Go by the original Match Result. To check purchases, open **Purchase Timeline → Original match** in the replay.

## Item Info

Open **Game Info → Item Info**. Missed a letter? Typing `genus` still brings up Genius Wand and Mythical Genius Wand.

Click **Favorite** to save an item in both Item Info and Build Planner. **Recent** shows what players bought in the last match you watched this session. **Clear** brings back the full list. Mythical items have purple frames. Forged components give you another way to build some items.

![Searching for genus finds both Genius Wands. The regular one is already in Favorites.](docs/screenshots/v114-item-search.jpg)

### Compare items

Click **Compare** on one item, then hover over another. The stats follow your career's balance settings. **Buy step** shows the cost of that part of the recipe. Click **Unpin** when you're done.

Here's Genius Wand next to its Mythical upgrade in **MLBB Original**. You get 11 more ability power and 5 haste. Magic penetration stays at 10.

![Genius Wand has 75 ability power. Mythical Genius Wand has 86 ability power and 5 haste.](docs/screenshots/v114-item-comparison.jpg)

### Shared passives

You can equip Malefic Gun and Malefic Roar together, but **Armor Buster** only applies once. Look just below the stat comparison for the warning. Build Planner also flags shared passives.

![Malefic Gun and Malefic Roar compared in Item Info with the Armor Buster warning](docs/screenshots/v114-shared-passive.jpg)

## Pregame builds

Open **Tactics → Builds** after the draft. Pin the items you want and leave the other slots empty for Smart Builds. Save before starting the match. **Apply To All Players** uses your saved builds for both teams.

You can also open **Statistics → Build Stats → Build Planner** to plan up to six items per champion and role. It shows the first purchase, the first completed item and any pins that get moved or skipped. You can save alternate builds here too. In the example below, Raptor Machete is pinned but won't be bought until you switch back to Classic Jungle.

![Build Planner showing a jungle build, a search for Immortality and a pin that needs Classic Jungle](docs/screenshots/jungle-pin-warning.png)

### Smart Builds

In solo careers, the game still decides who plays each lane. Smart Builds looks at the champion, their lane and both teams when filling empty slots. Your pins and anything you buy in Control take priority.

With MLBB Heroes, Johnson can still build tank in gold lane. Layla can keep Haas's Claws and Berserker's Fury when she roams. Thamuz can pick up War Axe and Corrosion Scythe.

Here's a match with the base game's champions. On the left, Fighter built Cursed Helmet and Blade Armor. Gunner went for Haas's Claws, Berserker's Fury and Wind of Nature.

![Match Result showing Fighter's defensive items and Gunner's crit build on Rapid Storm](docs/screenshots/v114-smart-builds.jpg)

## Item Impact Report

Open **Match Result → Purchase Timeline → Item Impact**. Filter by team or champion to see what triggered. You can check Immortality revives, item damage and how much defense Thunder Belt added.

In the match above, Gunner triggered Wind of Nature once and landed seven anti-heal hits with Sea Halberd. The report counts hits on champions. It doesn't estimate how much healing they lost.

![Item Impact Report showing Wind Chant activations, anti-heal hits and other effects for both teams](docs/screenshots/v114-item-impact.jpg)

Upgrading an item keeps the earlier tier's effects in the total. Older matches may have a Purchase Timeline without an impact report.

In this match, Cavalry revived twice with **Mythical Immortality**. Fighter used **Mythical Winter Crown** twice.

![Cavalry’s two revivals and Fighter’s two stasis activations in Item Impact](docs/screenshots/v1141-revivals.jpg)

The report may miss a Sky Piercer execution.

## Item VFX

If teamfights get hard to follow, go to **Options → Competition → Item VFX**. You'll find it beside **Late-game swaps**.

- **High** shows all effects.
- **Medium** cuts back on frequent hit effects.
- **Low** hides more bursts but keeps important effects like defensive triggers and executions.

The setting is saved on this computer and only affects the visuals.

![Competition options with Item VFX set to Medium next to the late-game swap settings](docs/screenshots/v114-item-vfx.jpg)

<details>
<summary>Lightning Truncheon in a fight</summary>

![Lightning Truncheon's strike in a match replay](docs/screenshots/match-effects.png)

</details>

## Builds and shop settings

### Build Stats and training

**Statistics → Build Stats** shows games, win rates and pick rates by champion, role and item slot. Filter by patch, balance or tier. You can still find results for removed champions in **Match History**.

<details>
<summary>Build Stats and the training editor</summary>

![Build Stats showing how often Archer bought each item in each of the six slots](docs/screenshots/build-stats.png)

To try a build before a career match, open **Training → 5v5 Composition Test → Tactics → Builds**. Check the first purchase and any blocked pins before starting the test.

![Six equipment slots per champion and a first-purchase warning in the training editor](docs/screenshots/v1.8-training-builds.png)

</details>

### Buying items

Go to **Options → Competition → Shop and equipment** between matches. **Fountain Only** is the default. **Buy Anywhere** lets players buy components and finish items away from base, even during a fight. The setting stays with your career and takes effect next match.

### Late-game swaps

Under **Options → Competition → Late-game swaps**, choose **Off** (default), **Conservative** for swaps at the fountain or **Adaptive** to allow swaps in the field with Buy Anywhere. All swaps are disabled in multiplayer.

Once a champion has six finished items, they can make one regular swap per match. They get a 50% refund on the old item and its components and need enough gold to cover the difference. For example, Sniper can trade Blade of Despair for Radiant Armor against heavy magic damage.

- If a champion owns Malefic Gun, three enemies need at least 75 armor each before a late swap can add Malefic Roar. Otherwise two enemies are enough.
- Necklace of Durance and Evil Hunter already count as anti-heal. A champion who owns either won't spend a swap just to get anti-heal again.

#### Replacing boots

Turn on late-game swaps, then set **Replace boots**. It starts **Off**. **Marksmen only** covers the game's Range class. **Damage dealers** adds Magician, Assassin and non-tank Melee champions. You can also pick **All champions**.

A champion can replace one pair of finished boots in addition to the regular swap. A marksman might buy Windtalker for movement and crit, Malefic Roar against armor or Sea Halberd against healing. Pinned gear, Roam boots and Retribution boots stay protected.

#### Checking a swap

Open **Match Result → Purchase Timeline → Swaps only**. You'll see what the player sold, why they switched and how much they paid after the refund. In this match, Sniper sold Swift Boots for 160 G and paid 870 G for Malefic Roar after the refund.

![Sniper replacing Swift Boots with Malefic Roar in the Purchase Timeline](docs/screenshots/v112-boot-sale.png)

Item Stats counts both exchanges. Build Stats shows the final six slots. Each saved set keeps the item balance and boots rules used in that match.

<details>
<summary>Swap settings, refunds and the original match in a replay</summary>

Earlier versions called the shop setting **Item Purchases**. It's now under **Shop and equipment**.

![Buy Anywhere and Adaptive selected in an earlier version of Competition options](docs/screenshots/late-game-swaps.png)

![Two swaps in Match Result cost 538 G after 1,467 G in refunds](docs/screenshots/swap-receipts.png)

In a saved replay, open **Purchase Timeline → Original match** to check the same transactions.

![The original two swaps and their refunds displayed over the replay](docs/screenshots/original-match-swaps.png)

</details>

### Jungle equipment

Open **Options → Competition → Jungle Equipment**. Your choice applies from the next match.

- **Classic Jungle** uses Hunter's Knife and its upgrades, Star Shard, Raptor Machete and Beast Killer. Existing careers default to Classic. Multiplayer uses it too.
- **Boots + Retribution** lets junglers finish low-health neutral monsters automatically once they buy Boots. With Modern boots off, finish the boots and earn five monster kills, hero kills or hero assists to unlock Retribution against heroes.

In **Tactics → Builds**, choose a blessing, leave it on **Auto** or pick **None**. **Ice** steals movement speed, **Flame** steals attack and ability power, and **Bloody** drains health. Hover over the boots during a match to see the cooldown and unlock progress.

![The Flame Retribution badge and unlock progress on Wizard Boots during a match](docs/screenshots/v1.8-wizard-boots-retribution.png)

<details>
<summary>Jungle options, starter boots and Ice Retribution</summary>

![Boots + Retribution selected in an earlier version of Competition options](docs/screenshots/jungle-equipment.png)

Look for a blue snowflake, orange flame or pink drop on the boots. The badge stays when the jungler upgrades them.

![Ice and Bloody Retribution badges on the two junglers' starter Boots](docs/screenshots/retribution-boots.png)

![Ice Retribution hitting its target during a fight](docs/screenshots/v113-ice.png)

</details>

**Force Jungle First** prioritizes the current jungle gear. **Force Roam Boots First** prioritizes Support footwear.

### Modern boots and roam

**Modern boots**, **Modern roam** and **Potions** are separate switches under **Options → Competition → Shop and equipment**. All three start off in existing careers.

With **Modern boots** on, Rapid Boots keeps its movement speed in combat. Ancient Ghostatue adds its own boost out of combat. You can buy both, but you're still limited to one pair of boots.

With **Boots + Retribution** and **Modern boots** on, junglers can cast on heroes at five credits while still wearing basic boots. At 15 credits, wearing boots gives 5 attack, 5 ability power and 50 HP. Selling boots pauses the blessing. You keep your credits and cooldown.

With **Modern roam** on, the blessing unlocks at 60 earned roam gold by default.

- **Dire Hit** builds Force as you move. At 20 or more stacks, hitting a hero spends the stacks to deal true damage.
- **Encourage** gives nearby allies 20 armor and 20 magic resistance.
- **Favor** heals an injured ally for 400 HP.
- **Conceal** gives 40% movement speed for up to five seconds.

### Potions

After completing six items, a champion can buy a two-minute potion for 480 G. Shop rules still apply and swaps come first. Only one potion can be active at a time. It doesn't take up a slot.

- **Power** gives 14 attack and 15% basic attack lifesteal. Look for red embers.
- **Magic** gives 17 ability power and 10 haste. Look for blue stars.
- **Rock** gives 250 HP and 5% damage reduction. Look for green stones.

The timer on the last item keeps running while the champion is dead. Any time left carries over on respawn. You can check the payment in **Purchase Timeline**.

<details>
<summary>Power, Magic and Rock potion effects</summary>

![Red embers around a champion with a Power potion](docs/screenshots/v113-power.png)

![Blue stars from a Magic potion](docs/screenshots/v113-magic.png)

![Green stones from a Rock potion](docs/screenshots/v113-rock.png)

</details>

## Item settings

### Item balance

Open **Options → Competition → Item balance** between matches. Each career keeps its own settings. **Game Info → Item Info** shows the values you're playing with.

- **TFM2 Balanced** keeps your configuration and career patches. It's the default for existing careers.
- **MLBB Original** uses the supported stats from the bundled MLBB data. Blade of Despair gives 160 attack, Holy Crystal gives 165 magic power and Guardian Helmet gives 1,800 HP.
- **Custom** lets you click **Power**, **HP** and **Def** to cycle from 50% to 200% in 25% steps. Power covers attack, magic power and adaptive attack. HP includes regeneration. Def covers both defenses.

Some passives and Legacy items use TFM2 values. Mana and flat movement speed work differently in TFM2. Under **Item Rules**, choose how many Mythical items a build can use. Pick **No Mythicals** to turn them off.

### Item patches and patch notes

Open **Options → Competition → Item Patcher Settings**. To hide the announcements and keep the balance changes, leave **Automatic Item Patches** on and turn **Item Patch Notes** off.

![Item Patcher Settings with Automatic Item Patches on and Item Patch Notes off](docs/screenshots/v113-patch-notes.png)

- **Automatic Item Patches** controls scheduled balance changes. Turn it off to keep the current values and use manual patches. Turning it back on can apply a due patch right away. Patch Frequency keeps its setting.
- **Item Patch Notes** controls announcements for scheduled and manual patches. It leaves existing messages and other game news alone.

Both switches save per career. Until you change Automatic Item Patches, the game uses `automatic` from `config-autopatch.json`, which defaults to on. The separate `enabled` setting controls the entire patch system.

<details>
<summary>Editing item passives</summary>

Select an item and open **Passive Editor**. Check the live preview before applying the change.

![Blood Wings in the Passive Editor with the current values and a live preview of the changes](docs/screenshots/passive-editor.png)

</details>

### Legacy equipment

Choose **Legacy** in Item Info or the build picker. Great Sword and Wild Sword build into Evil Hunter. Spirit Wheel builds into Soul Scroll, and the two share a Soul Steal counter.

![Spirit Wheel in the Legacy list with Soul Steal and the upgrade to Soul Scroll](docs/screenshots/v1.8-legacy-items.png)

You'll also find Ancient Ghostatue, Wizard Boots, Boots of Tranquility, Disaster Truncheon, Iron Mask, Courage Bulwark and Necklace of Durance here.

- Iron Mask only gives assist gold to a Support. Wizard Boots and the mask line share one assist-gold cap.
- Wizard Boots and Boots of Tranquility can carry a jungle or roam blessing depending on the champion's role.
- Necklace of Durance and its Mythical upgrade restore 20% of the wearer's max HP over two seconds on level-up.

<details>
<summary>Hunter's Knife and Classic Jungle upgrades</summary>

![The Legacy filter showing Hunter's Knife and its three upgrade paths](docs/screenshots/jungle-legacy-filter.png)

</details>

### Item combinations

Smart Builds can buy a second anti-heal item when the champion benefits from both.

- Tanks that scale with ability power can pair **Dominance Ice** with **Glowing Wand**. Tanks that scale with attack can pair it with **Sea Halberd**. Hybrid tanks can use either.
- Hybrid champions can take **Glowing Wand** and **Sea Halberd** together. Lifebane still reduces healing and new shields only once.
- Supports can build **Fleeting Time** or **Winter Crown**. Smart Builds can suggest **Flask of the Oasis** in any lane if the champion can heal or shield an ally. A self-heal or self-shield alone doesn't qualify.
- Smart Builds skips **Twilight Armor** and **Mythical Twilight Armor**. Old saves keep their purchase history. If a preset pins either one, the game fills that slot automatically.
- You can pin **Wind of Nature** and **Winter Crown** together. Each waits for the other's protection to end. Smart Builds picks at most one of the two on its own.

### Immortality and Winter Crown

A hit that was already on the way could kill a champion while **Immortality** was bringing them back. They're now protected until the revive finishes.

**Winter Crown** also stops those hits from taking HP or eating through an existing **Blood Wings** shield while the champion is frozen. Other temporary shields can still time out during the freeze.

![Two champions frozen by Winter Crown in the middle lane](docs/screenshots/v1141-winter-crown.png)

### Item stats and passives

In **MLBB Original**, all 62 Mythical upgrades add 15% to supported stats and 5 haste. The bonus applies to attack, ability power, adaptive attack, HP, HP regeneration, armor, magic resistance and attack speed. The game rounds each value to a whole number.

- **Adaptive Attack** shows both bonuses in Item Info. In MLBB Original, Sky Piercer gives 60 ability power if ability power is higher than attack. Otherwise it gives 36 attack.
- v1.13.0 fixed physical penetration, magic penetration, lifesteal and spell vamp in MLBB Original. Lifesteal and spell vamp count each eligible hit once, even when several items register it.
- **Golden Staff** converts equipment crit chance using your current balance settings. Smart Builds accounts for the extra attack speed and avoids pairing it with Berserker's Fury.
- **Sea Halberd** checks whether the target has more bonus HP from equipment than the wearer.
- **Starlium Scythe** and **Calamity Reaper** share one bonus hit and cooldown. The higher tier takes priority. At the same tier, the earlier slot wins. Endless Battle works separately.

These three items use the champion's main class even if they change lanes.

- **War Axe** gives marksmen, mages and supports half the attack per stack and half the true damage at full stacks.
- **Thunder Belt** gives marksmen, mages and assassins one defense gain for every two qualifying hits.
- **Rose Gold Meteor** uses attack from equipment for Dragon Scale. Fighters get the full defense bonus. Other classes get half.

## Credits

MLBB Items by Bl0rryFac3, based on shirograhm's Riot Games Item Expansion Pack. The original Legacy item icons come from the Mobile Legends wiki. Mobile Legends: Bang Bang equipment names and artwork belong to their respective rights holders.
