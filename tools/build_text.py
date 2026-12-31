#!/usr/bin/env python3
"""Describe implemented TFM2 behavior, never copy unimplemented MLBB promises."""
from pathlib import Path
import json
from tooltip_markup import colour_tooltip
R=Path(__file__).resolve().parents[1]
mechanics={
'berserkers_fury':'Critical basic hits deal 30% more hit damage and a delayed true-damage proc equal to 12% of the original hit.',
'blade_of_despair':'Deal 25% more hit damage against enemy champions below 50% HP. TFM2 adaptation of Despair.',
'blade_of_the_heptaseas':'After 5 seconds without dealing or taking champion combat damage, the next basic hit adds 56 + 40% total Attack physical damage and a 40% slow for 1.5 seconds.',
'corrosion_scythe':'Basic hits add 28 physical damage, stack an 8% slow up to 40%, and stack 6% Attack Speed up to 30%. Stacks reset after 5 seconds out of combat. Slow lasts 1.5 seconds; Attack Speed lasts 3 seconds.',
'demon_hunter_sword':'Basic hits add physical damage equal to 8% current target HP, capped at 60 against non-champions. Heal 10 + 4 per level per basic hit, halved against non-champions.',
'endless_battle':'After a Skill 1 or Skill 2 cooldown starts, the next basic hit within 3 seconds adds 60% total Attack true damage and heals 28 + 40% total Attack. Cooldown: 1.5 seconds.',
'golden_staff':'Every third non-critical basic hit adds 80% total Attack physical damage and grants 80% Attack Speed for 1 second. TFM2 adaptation: no crit conversion, attack-speed cap override, or replay of other items on-hit callbacks.',
'great_dragon_spear':'An Ultimate cooldown start grants 30% Movement Speed for 7.5 seconds. Cooldown: 15 seconds.',
'haas_claws':'Critical basic hits grant 20% Attack Speed for 2 seconds.',
'hunter_strike':'Five consecutive hits on the same target grant 35% Movement Speed for 3 seconds. Cooldown: 8 seconds. TFM2 adaptation uses constant speed instead of decay.',
'malefic_gun':'Basic hits grant 10% Movement Speed and +4 attack range for 0.5 seconds. Also grants 30% Armor Penetration in its stat block.',
'malefic_roar':'Hits grant bonus Armor Penetration equal to target Armor / 10, capped at 30%, for 2 seconds. Base stat grants 30% penetration. Bonus affects subsequent hits.',
'rose_gold_meteor':'Gain Armor and Magic Resist equal to total Attack / 4, capped at 35. On surviving damage below 30% HP, gain a 42-per-level shield and 25% Movement Speed for 3 seconds. Cooldown: 60 seconds.',
'sea_halberd':'Hits reduce target healing by 40% for 3 seconds. Deal 8% more hit damage against targets with higher maximum HP. TFM2 adaptation compares total HP and does not reduce shields.',
'war_axe':'Dealing damage stacks +4 Attack once per second, up to 6 stacks. At full stacks, that once-per-second hit also adds 10% true damage. Attack buff lasts 4 seconds. Stacks reset after 5 seconds out of combat.',
'wind_of_nature':'Automatic active: surviving damage below 30% HP grants immunity to basic-attack damage for 2 seconds. Cooldown: 90 seconds. TFM2 adaptation protects against basic attacks of either damage type, not all physical skills.',
'windtalker':'Basic hits trigger magic damage on up to 3 enemies within 60 range of the target: 50 + 5 per level. Cooldown: 4 seconds, reduced by 0.2 seconds per basic hit. Targets are selected by engine entity order.',
'blood_wings':'Guard owns one persistent shield layer: 280 + total Magic Power (Mythical 350 + 125% Magic Power), raised/cut once by recipient shield modifiers. Only damage to this layer restarts its 20-second refill timer. Partial shields refill after that quiet interval; undamaged shields do not refresh periodically. Other shield layers are untouched. Grant 10% Movement Speed while Guard remains, or 50% for one second after its break. Unequipping/death removes only the owned layer and speed. Requires the verified 0.7.2 SDK-shield hook and shield-vector layout; duration-tag identity lasts over two simulated years.',
'clock_of_destiny':'Magic champion hits stack Armor and Magic Resist by 3 + level / 3, up to 6 stacks, at most once per 0.4 seconds. Buff lasts 5 seconds. Surviving damage below 30% HP instantly heals 15% max HP, once per 60 seconds. No mana effect.',
'concentrated_energy':'Magic hits stack +3 Magic Power, up to 6 stacks, at most once per 0.4 seconds. At full stacks, those gated magic hits deal 12% more damage. Magic Power buff lasts 5 seconds; stacks reset out of combat.',
'divine_glaive':'Hits grant bonus Magic Penetration equal to target Magic Resist / 10, capped at 20%, for 2 seconds. Bonus affects subsequent hits.',
'enchanted_talisman':'TFM2 mana substitution: +5 additional Ability Haste in the stat block. TFM2 has no mana regeneration or mana capacity.',
'feather_of_heaven':'Basic hits add 18 + 30% total Magic Power magic damage and stack 6% Attack Speed up to 30% for 3 seconds. Stacks reset out of combat.',
'flask_of_the_oasis':'Grants 12% outgoing heal and shield power through the native hook. An ally-targeted skill hitting an ally below 35% HP grants a 35-per-level shield for 3 seconds and reduces the caster Skill 1/2 cooldowns by 2 seconds. Cooldown: 60 seconds shared by this item, not per ally. No delayed threshold watcher.',
'genius_wand':'Magic hits on champions stack Magic Resist reduction by 2 + level / 3, up to 3 stacks, lasting 2 seconds. Stack counter is shared by this item across targets; individual target debuffs are separate.',
'glowing_wand':'Hits reduce target healing by 40% for 3 seconds. Magic hits additionally burn for 1% target max HP per second for 3 seconds. No shield reduction.',
'holy_crystal':'Grants a fixed 28% Magic Power multiplier in its stat block. TFM2 adaptation replaces the MLBB level-scaled multiplier.',
'ice_queen_wand':'Skill hits stack a 10% slow up to 30%, lasting 2 seconds, at most once per 0.4 seconds. Stack counter is shared across targets and resets out of combat.',
'lightning_truncheon':'Every 6 seconds a skill hit echoes for 85 + 85% total Magic Power magic damage to enemies within 60 range of its target.',
'starlium_scythe':'After a Skill 1 or Skill 2 cooldown starts, the next basic hit within 3 seconds adds 30 + 60% total Magic Power true damage and slows by 15% for 1.5 seconds. Cooldown: 1.5 seconds.',
'wishing_lantern':'Every 315 pre-mitigation magic damage dealt to champions triggers magic damage equal to 8% current target HP. Threshold carry is shared across targets; at most one proc per qualifying hit.',
'antique_cuirass':'Taking non-basic-attack damage stacks an Attack reduction on the attacker: 6% per stack, up to 18%, for 2 seconds. Item procs are excluded. Stack counter is shared across attackers.',
'blade_armor':'Basic attacks taken reflect physical damage equal to 30% + 0.2% per point of total Armor of the incoming damage and slow the attacker by 15% for 1 second. Also grants 15% basic-attack damage reduction in its stats.',
'brute_force_breastplate':'Dealing damage stacks +2 Attack, +3 Magic Power and +2% Movement Speed once per second, up to 6 stacks. At full stacks gain 25% Tenacity. Buff lasts 4 seconds; stacks reset out of combat.',
'chastise_pauldron':'Taking non-item damage reduces attacker Attack Speed by 25% for 2 seconds. Surviving below 30% HP instantly heals 20% max HP, once per 60 seconds. No attack-speed-cap change.',
'cursed_helmet':'Every half second burn enemies within 60 range for 0.6% carrier max HP magic damage and reduce their Armor and Magic Resist by 6 for 3 seconds. No special minion multiplier.',
'dominance_ice':'Every half second gain +6 Armor and Magic Resist per nearby enemy champion within 60 range, capped at +30. Nearby enemies suffer 40% healing reduction. No shield reduction.',
'guardian_helmet':'After 5 seconds without taking non-item damage, heal 2.5% max HP per second. Surviving a hit over 175 damage instantly refunds 30% of its excess as a heal. Refunds cannot prevent death.',
'immortality':'While ready, a native landing record confirms lethal damage after shield absorption and typed protection; merely reaching 1 HP is insufficient. The one-time lethal rescue then banishes for 2.5 seconds and returns at 16% max HP with a 50 + 25-per-level shield for 3 seconds. Cooldown: 210 seconds, shared across copies, upgrade and rebuy; a pending recovery transfers to the new owner. Requires the landing hook; unavailable tracking disables the guard. This is guarded recovery, not true death/kill credit.',
'oracle':'TFM2 adaptation: +8 flat HP regeneration before stat scaling. There is no incoming-heal or incoming-shield multiplier in this implementation.',
'queens_wings':'Surviving damage below 40% HP grants 30% damage reduction for 3 seconds and reduces Skill 1/2 cooldowns by 2 seconds, once per 60 seconds. Also gain up to 15% Attack and Magic Power as HP falls. This stat multiplier replaces MLBB final damage amplification.',
'radiant_armor':'Taking magic damage stacks Magic Resist by 3 + level / 2, up to 6 stacks, at most once per 0.4 seconds. Buff lasts 5 seconds; stacks reset out of combat. Radiant Armor is the base MLBB item; its upgrade is Mythical Radiant Armor.',
'thunder_belt':'Every 4 seconds, a basic hit adds 18 + 35% total Armor and Magic Resist true damage and a 90% slow for 0.3 seconds. Champion procs permanently grant +1 Armor and Magic Resist. TFM2 adaptation hits one target and scales from total defenses.',
'twilight_armor':'Surviving a hit over 175 damage refunds 20% + 0.02% per max HP of its excess, capped at 80%, as a heal. Surviving damage below 30% HP also instantly heals 20% max HP once per 60 seconds. Refunds cannot prevent death.',
'valkyries_shield':'Taking magic damage grants 33% Magic Resist for 3 seconds. TFM2 adaptation uses a resistance buff, without MLBB first-hit reduction or out-of-combat rearm.',
'fleeting_time':'Champion kills and assists reduce the remaining Ultimate cooldown by 30%.',
'sky_piercer':'After a hit, execute champions at or below 4% HP with a delayed true-damage proc. Champion kills add 10 stacks, capped at 80; each raises the threshold by 0.1%. Lose 30% stacks on death. Stacks survive Mythical upgrade.',
'winter_crown':'Automatic active: while alive and targetable below 30% HP, enter untargetable, damage-immune stasis for 2 seconds. Cooldown: 100 seconds. No manual item button.',
'demon_shoes':'TFM2 mana substitution: champion kills reduce remaining Skill 1/2 cooldowns by 20%. No mana effect.',
'rapid_boots':'Gain another 10% Movement Speed after 5 seconds without dealing or taking damage. Slow reduction is represented as general Tenacity in the stat block.',
'warrior_boots':'Taking basic attacks stacks +3 Armor up to +15. Refreshed while in combat; counter resets after 5 seconds out of combat.',
'elegant_gem':'Surviving damage below 30% HP instantly heals 15% max HP once per 60 seconds. No mana effect.',
'magic_necklace':'TFM2 mana substitution: 3 Ability Haste instead of mana regeneration.',
'magic_blade':'Surviving damage below 30% HP grants a 21-per-level shield and 25% Movement Speed for 3 seconds, once per 60 seconds.',
'swift_crossbow':'Basic hits add 14 adaptive damage (magic when total Magic Power exceeds Attack, otherwise physical) and stack +3% Attack Speed up to +15% for 3 seconds.',
'azure_blade':'After a Skill 1/2 cooldown starts, the next basic hit within 3 seconds adds 18 true damage. Cooldown: 1.5 seconds.',
'black_ice_shield':'Every half second gain +3 Armor and Magic Resist per enemy champion within 60 range, capped at +15.',
'dreadnaught_armor':'Taking skill damage stacks a 4% Attack reduction on the attacker up to 12%, for 2 seconds. Stack counter shared across attackers.',
'molten_essence':'Burn enemies within 60 range for 0.6% carrier max HP per second. No special minion multiplier.',
'tough_boots':'Tenacity in the stat block represents the crowd-control-duration reduction.',
'power_crystal':'TFM2 mana substitution: 3 Ability Haste instead of mana capacity.'}
mechanics.update({'corrosion_scythe': 'Basic hits queue 28 physical attack-effect damage and stack a target-local 8% slow up to 40% for 1.5 seconds (half strength for ranged carriers). Eligible Golden Staff repeats contribute attack effects and stacks. Shared Impulse grants 6% Attack Speed per stack, up to 30%, for 3 seconds; stronger finished Impulse supersedes Swift Crossbow.', 'endless_battle': 'A detected Skill 1, Skill 2 or Ultimate cooldown start arms the next basic hit for 3 seconds. It queues 60% total Attack true damage and heals 28 + 40% total Attack. Cooldown: 1.5 seconds. Cooldown transitions approximate cast events.', 'golden_staff': 'Converts observed initial non-equipment crit plus current catalog equipment crit to Attack Speed and suppresses crit. Every third non-critical basic hit repeats eligible DHS/Corrosion/Crossbow/Feather attack effects twice and grants 80% Attack Speed for 0.5 seconds. It does not triple the original attack. TFM2 limits: same-tick/target hits share an event; later non-equipment crit changes, hero skill attack-effect inheritance and attack-speed-cap overrides are not fully modeled.', 'hunter_strike': 'Five hits on the same champion or monster grant 50% Movement Speed decaying to zero over 3 seconds. Cooldown: 8 seconds. Ordinary lane minions and towers do not qualify.', 'malefic_roar': 'Native penetration policy: shared Armor Buster grants 30% Physical Penetration once across Malefic Roar and Malefic Gun; Roar adds target Armor / 10, capped at 30%, for that hit. No lingering target-derived penetration buff.', 'malefic_gun': 'Shared Armor Buster grants 30% Physical Penetration, without stacking a second copy from Malefic Roar. Basic hits grant 10% Movement Speed and +4 attack range for 0.5 seconds. The range rule is still a TFM2 approximation.', 'sea_halberd': 'Damage applies shared Lifebane: 40% less healing and newly gained shields for 3 seconds. Existing shield layers are preserved. Deal 8% more hit damage against targets with higher total maximum HP; total HP remains the TFM2 substitute for bonus HP.', 'war_axe': 'Dealing non-recursive damage gains +4 Attack per stack, at most once per second, up to 6 stacks for 4 seconds. At full stacks, every eligible hit queues 10% extra true damage. True item procs cannot recursively trigger it. MLBB role penalties are not yet modeled.', 'wind_of_nature': 'Automatic active: taking damage while already below 30% HP activates physical-damage immunity for 90-second cooldown. Duration: 2 seconds for the TFM2 Range class, 1 second otherwise. The native landing hook blocks physical skills and basic hits; magic basic attacks and true damage remain effective. No manual item button.', 'clock_of_destiny': 'Magic champion hits gain timed defensive stacks, at most once per 0.4 seconds, up to 6 for 5 seconds. Each stack grants 4.5 + 0.5 per level Armor and Magic Resist. Shared Gift: below half HP, restore 15% max HP over 3 seconds, once per 60 seconds. Clock supersedes Elegant Gem; no mana effect.', 'concentrated_energy': 'Magic damage gains +3 Magic Power per timed stack, at most once per 0.4 seconds, up to 6 for 5 seconds. At full stacks every eligible magic hit deals 12% more damage; the stack acquisition interval does not gate the damage bonus.', 'divine_glaive': 'Native penetration policy applies 40% Magic Penetration plus target Magic Resist / 10, capped at another 20%, to that hit. Flat magic penetration is separate and applied after percentage penetration.', 'feather_of_heaven': 'Basic hits queue 18 + 30% total Magic Power magic attack-effect damage. Shared Impulse grants 6% Attack Speed per stack, up to 30%, for 3 seconds. Golden Staff repeats eligible effects; stronger finished Impulse supersedes Swift Crossbow.', 'flask_of_the_oasis': 'Grants 12% outgoing heal/shield power on attributed native casts. An actual ally heal or attributed native shield starts a 3-second Blessing window. Below 35% HP during the window, grant a 35-per-caster-level shield for 3 seconds and reduce caster Skill 1/2 cooldowns by 2 seconds. Cooldown: 60 seconds per recipient. Direct SDK shields lack caster attribution: they receive incoming Oracle/Lifebane, but cannot independently start Blessing or receive outgoing power.', 'genius_wand': 'Magic champion damage applies target-local Magic Resist reduction stacks: 2 + level / 3 per stack, up to 3 for 2 seconds. Flat magic penetration is applied separately by the native policy.', 'glowing_wand': 'Damage applies shared Lifebane: 40% less healing and newly gained shields for 3 seconds. Non-item magic hits additionally burn for 1% target max HP per second for 3 seconds. Burn damage can refresh Lifebane and interact with defensive magic passives without restarting its own burn indefinitely.', 'holy_crystal': 'Gain 21% to 35% additional Magic Power, scaling from carrier level 1 to 15.', 'ice_queen_wand': 'Champion skill hits apply a target-local 10% slow per stack, up to 30%, for 2 seconds. At most one stack per target per 0.4 seconds; expired counters restart at one.', 'starlium_scythe': 'A detected Skill 1, Skill 2 or Ultimate cooldown start arms the next basic hit for 3 seconds. It queues 30 + 60% total Magic Power true damage and a 15% slow for 1.5 seconds. Cooldown: 1.5 seconds. Crisis and Endless Battle Divine Justice have separate identities.', 'wishing_lantern': 'Each target accumulates eligible resolved magic-hit damage separately. Every 315 damage queues a magic proc equal to 8% current target HP. Multiple thresholds can proc from one hit (32 immediate enqueues maximum, excess retained). Each queued proc re-reads current HP; item procs cannot recursively accumulate themselves.', 'antique_cuirass': 'Skill damage applies shared, attacker-local Deter for 2 seconds: each stack reduces subsequent physical damage by 8%, up to 24%. It does not reduce Attack or magic damage. Stronger Deter supersedes Dreadnaught Armor. Native policy starts the reduction after the triggering simulation tick.', 'brute_force_breastplate': 'Dealing eligible damage gains a timed stack once per second, up to 6 for 4 seconds. Each gives either +2 Attack or +3 Magic Power (chosen from current total offensive stats), and +2% Movement Speed. At full stacks gain 25% Tenacity. Bonus-stat adaptive selection remains a TFM2 approximation.', 'chastise_pauldron': 'Taking damage reduces the attacker to 80% of observed normal Attack Speed for 2 seconds, accounting for an existing copy of the same debuff. This models speed strength; MLBB attack-speed-cap changes are not implemented. Surviving below 30% HP restores 20% max HP over 2 seconds, once per 60 seconds.', 'guardian_helmet': 'After 5 seconds without dealing champion damage or taking damage, recover 2.5% max HP per second. The native landing hook queues a heal for 30% + a calibrated max-HP term of resolved damage above 175; healing occurs next tick only if alive. A lethal hit remains lethal. This is a healing refund, not immunity.', 'oracle': 'Native recipient policy raises incoming healing and new shields by 25%, including direct SDK shields, regeneration and vamp. Lifebane reduces the new shield once; existing shields are preserved. No fake flat regeneration bonus.', 'radiant_armor': 'Taking magic damage, including item damage, gains timed Magic Resist stacks: 3 + level / 2 per stack, up to 6 for 5 seconds, at most one per 0.4 seconds. Expired stacks restart at one. Flat resistance is the calibrated TFM2 rule; Radiant Armor is unrelated to the Mythical tier name.', 'valkyries_shield': 'Athena/Valkyrie alias: the first magic hit starts a 3-second window with 25% magic damage reduction, including that first hit. Rearms after 5 seconds without a magic hit. Uses the verified native landing hook, rather than a delayed Magic Resist buff.', 'elegant_gem': 'Shared Gift: below half HP, restore 15% max HP over 3 seconds, once per 60 seconds. Clock of Destiny supersedes this component effect. No mana effect.', 'dreadnaught_armor': 'Skill damage applies shared, attacker-local Deter: 4% less subsequent physical damage per stack, up to 12%, for 2 seconds. Antique Cuirass supersedes it. Native policy starts after the triggering simulation tick.', 'black_ice_shield': 'Every half second gain +3 Armor and Magic Resist per enemy champion within 42.6 range, capped at +15. Shares Fortress Shield identity with Dominance Ice, whose stronger effect takes precedence.', 'swift_crossbow': 'Basic hits queue 14 adaptive attack-effect damage (magic if current total Magic Power exceeds Attack). Shared Impulse adds 3% Attack Speed per stack, up to 15% for 3 seconds. Finished Impulse supersedes the component; eligible Golden Staff effects repeat.'})
# Player copy is maintained separately from implementation notes below.
mechanics['dominance_ice']='Nearby enemies receive shared Lifebane: 40% less healing and newly granted shields. Existing shield layers are not changed. Fortress grants 6 Armor/MR per nearby champion, capped at 30.'
mechanics['azure_blade']='A detected Skill 1, Skill 2 or Ultimate cooldown start arms 18 true on-hit damage for 3 seconds. Cooldown: 1.5 seconds.'
mechanics['haas_claws'] += ' Basic hits heal for 12% of actual enemy HP lost (15% Mythical), excluding structures.'
mechanics['concentrated_energy'] += ' Basic hits and skill hits heal for 12% of actual enemy HP lost (15% Mythical), excluding structures and damage tagged as periodic or item damage.'
specs=json.loads((R/'catalog/equipment.json').read_text());raw=json.loads((R/'catalog/arena-import.json').read_text());raw['mlbb_dagger']=raw['dagger']
# Every promised passive must have a behavior entry, including advanced components.
mechanics.update({s['key']:s['mechanics'] for s in json.loads((R/'catalog/classic_jungle.json').read_text())})
mechanics.update({
    'legacy_windtalker': 'Shares Typhoon with Windtalker. Each Typhoon proc also grants 10% Movement Speed for 1 second.',
    'bloodlust_axe': 'Skill hits heal for 12% of eligible enemy HP damage, excluding structures.',
    'deadly_blade': 'Basic hits against champions apply shared Lifebane for 1.5 seconds, reducing healing and new shields by 40%.',
})
for key in ('calamity_reaper', 'scarlet_phantom', 'shadow_twinblades', 'ice_force', 'bloodthirsty_king'):
 mechanics[key] = json.loads((R/'catalog/player_tooltips.json').read_text())[key]['base']
missing=[s['key'] for s in specs if not s.get('restored_legacy') and not s.get('custom_adaptation') and (raw[s['key']]['has_passive'] or raw[s['key']]['has_active']) and s['key'] not in mechanics]
# Use the reviewed player descriptions for items updated by rc.27.
reviewed = json.loads((R/'catalog/player_tooltips.json').read_text())
for spec in specs:
 key = spec['key']
 if spec.get('restored_legacy') and key not in mechanics and reviewed[key]['base']:
  mechanics[key] = reviewed[key]['base']
for key in ('malefic_gun', 'legacy_windtalker', 'feather_of_heaven', 'wind_of_nature', 'vampire_mallet', 'magic_blade', 'rose_gold_meteor', 'ice_queen_wand', 'mystic_container', 'queens_wings', 'star_shard', 'war_axe', 'starlium_scythe', 'shadow_twinblades'):
 mechanics[key] = reviewed[key]['base']
for key in ('war_axe','thunder_belt','rose_gold_meteor','sea_halberd','starlium_scythe','calamity_reaper','wind_of_nature','winter_crown'):
 mechanics[key] = reviewed[key]['base']
mechanics['golden_staff'] = mechanics['golden_staff'].replace('current catalog equipment crit','current equipment crit including balance and patch adjustments')
print('Additional components requiring review:',missing)
(R/'catalog/mechanics.json').write_text(json.dumps(mechanics,indent=2)+'\n')
old=json.loads((R/'text/item.i18n').read_text());en={k:v for k,v in old['en'].items() if k in ['category','info','tier_header','related','tier','spec']}
en['tier_header']={'1':'Basic Components','2':'Advanced Components','3':'Forged Components' ,'4':'Finished Equipment','5':'Mythical Equipment','boots':'Boots'}
player=json.loads((R/'catalog/player_tooltips.json').read_text())
assert set(player)=={s['key'] for s in specs}, 'Every equipment entry needs reviewed player copy'
for s in specs:
 def description(form):
  desc=player[s['key']][form]
  if 'adaptive_force' in s['stats']:
   n=s['stats']['adaptive_force']
   desc=f'Adaptive Attack: +{n} Ability Power or +{(n*6+5)//10} Attack Damage.'+('\n'+desc if desc else '')
  if s['stats'].get('flat_physical_penetration'):desc+=('\n' if desc else '')+'+'+str(s['stats']['flat_physical_penetration'])+' Physical Penetration.'
  if s['stats'].get('flat_magic_penetration'):desc+=('\n' if desc else '')+'+'+str(s['stats']['flat_magic_penetration'])+' Magic Penetration.'
  if s.get('legacy'):desc='Retired equipment.\n'+desc
  return '\n'+colour_tooltip(desc) if desc else ''
 en[s['key']]={'name':('Legacy ' if s.get('legacy') else '')+s['name'],'option':description('base')}
 if s['mythical']:en['mythical_'+s['key']]={'name':('Legacy ' if s.get('legacy') else '')+'Mythical '+s['name'],'option':description('mythical')}
for key,label in [('power_potion','Power Potion'),('magic_potion','Magic Potion'),('rock_potion','Rock Potion')]:
 en[key]={'name':label,'option':'Temporary effect. Uses no equipment slot.'}
stock_keys=['ironsword','dagger','steel_armor','mystic_cloak','arcane_crystal','vital_orb','soldiers_longsword','wind_dagger','gatekeepers_armor','night_hood','spirit_crystal','hardened_heart','ruinous_blade','twin_stormblade','black_knights_heavy_plate','dusk_raven','staff_of_rapture','ring_of_reincarnation','conquerors_greatsword','thunderclaw','eternal_iron_plate','souls_edge','angels_fang','hourglass_of_eternity','warlords_final_judgement','storm_sovereign','impregnable_fortress','veil_of_annihilation','prophet_of_the_abyss','giants_horn_shard']
for key in stock_keys:en[key]={'name':'[TFM2] '+key.replace('_',' ').title()}
# English fallback entries for all supported upstream locales; no false translated claims.
localized={locale:dict(en) for locale in old}
localized['it']['spec']={**en['spec'],**{'vamp': '<i#asset/base/ui/banpick/champion_stat_icon:vamp_0> Rubavita +{Value}%', 'hp_regen': '<i#asset/base/ui/banpick/champion_stat_icon:hp_regen_0> Rigenerazione PS al secondo +{Value}', 'attack_enemy_hp_ratio': 'Danno attacco base su PS max nemici +{Value}%', 'skill_enemy_hp_ratio': 'Danno abilità su PS max nemici +{Value}%', 'attack_my_hp_ratio': 'Danno sui propri PS max +{Value}%', 'shield_break': '\n\nAttacco: distrugge {Value}% dello scudo nemico'}}
(R/'text/item.i18n').write_text(json.dumps(localized,ensure_ascii=False,indent=2)+'\n')
u=json.loads((R/'text/ui.i18n').read_text())
def strings(v):
 if isinstance(v,str):return v.replace('Radiants','Mythicals').replace('Radiant','Mythical').replace('Legendary','Finished').replace('radiants','mythicals').replace('radiant','mythical')
 if isinstance(v,dict):return {k:strings(w) for k,w in v.items()}
 return v
u=strings(u)
def fallback_tiers(local, english):
 for k,v in english.items():
  if k.startswith('tier_') or 'item_rules' in k: local[k]=v
  elif isinstance(v,dict) and isinstance(local.get(k),dict): fallback_tiers(local[k],v)
for loc in u:fallback_tiers(u[loc],u['en'])
# Ensure rules labels use English fallback rather than stale translated Radiant wording.
for loc in u:
 for k,v in u['en']['builds'].items():
  if 'item_rules' in k or k.startswith('tier_'):u[loc]['builds'][k]=v
(R/'text/ui.i18n').write_text(json.dumps(u,ensure_ascii=False,indent=2)+'\n')
lines=['# Implemented equipment behavior','', 'All numbers describe this TFM2 adaptation, not current official MLBB patch values. Mythical is a custom upgrade tier. See README for calibration and limitations.','']
for s in specs:lines+=['## '+s['name'],'',f'Native tier {s["tier"]}; base price {s["price"]}; stats: `{json.dumps(s["stats"],sort_keys=True)}`.','',mechanics.get(s['key'],'Stats only; no scripted passive.'),'']
(R/'docs/EQUIPMENT_BEHAVIOR.md').write_text('\n'.join(lines))
