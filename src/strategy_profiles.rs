// MLBB Heroes 1.1.267. First two non-role preferences, subject to availability and timing.
use super::Kit::{self, *};
pub(super) const HEROES: &[(&str, Kit, &str, &str)] = &[
    // S1 adds attack and capped souls. Stacks can carry damage without a crit slot.
    (
        "mlbb_aldous",
        Bruiser,
        "endless_battle",
        "brute_force_breastplate",
    ),
    // AP and maximum HP feed Power. Drain uses the victim’s HP too. Needs contact time.
    ("mlbb_alice", Drain, "clock_of_destiny", "oracle"),
    // Beta follow-ups read attack. Repeated casts reward ramp and skill sustain.
    ("mlbb_alpha", Vamp, "war_axe", "bloodlust_axe"),
    // AP powers Love Waves. Protect the ally and keep the next cast ready. Verify how attachment credits heals.
    (
        "mlbb_angela",
        Aid,
        "flask_of_the_oasis",
        "enchanted_talisman",
    ),
    // Warmonger explicitly rolls crit and uses crit chance in damage. An actual exception to a melee crit penalty.
    ("mlbb_argus", Crit, "haas_claws", "berserkers_fury"),
    // Marks and repeated dashes reward attack and healing. Reach matters more than stationary attack speed.
    ("mlbb_arlott", Bruiser, "war_axe", "brute_force_breastplate"),
    // Mixed tags. The two spells use AP, while survival and control determine whether he gets a second action.
    ("mlbb_atlas", Front, "dominance_ice", "cursed_helmet"),
    // Cyclone uses attack and maximum HP. Contact time and finishing matter more than crit chance.
    ("mlbb_balmond", Bruiser, "war_axe", "cursed_helmet"),
    // Attack and HP contribute to skills. Stay close enough to keep stacks and weave a basic.
    (
        "mlbb_barats",
        Front,
        "thunder_belt",
        "brute_force_breastplate",
    ),
    // Thorns use HP. Incoming attacks create value, but survival still comes first.
    ("mlbb_belerick", Front, "cursed_helmet", "blade_armor"),
    // Native stacks add magic power. Do not translate a mobile mana build into mana value here.
    (
        "mlbb_cecilion",
        Wizard,
        "enchanted_talisman",
        "lightning_truncheon",
    ),
    // The combo reads attack. The enhanced hit temporarily suppresses crit. Check basic weave before choosing a proc.
    ("mlbb_chou", Burst, "hunter_strike", "endless_battle"),
    // AP and some attack enter enhanced offense. Ally restoration and frequency take priority.
    (
        "mlbb_estes",
        Aid,
        "flask_of_the_oasis",
        "enchanted_talisman",
    ),
    // Fork, ball and delayed burst read AP. Concentrate one control window and its follow-up.
    ("mlbb_eudora", Wizard, "genius_wand", "lightning_truncheon"),
    // Cable tornado and finisher scale with attack. Travel and resource windows limit sustained stationary attacks.
    ("mlbb_fanny", Burst, "hunter_strike", "war_axe"),
    // Attack helps the hook. Maximum HP contributes to Fury. A hook does not create a repeated basic-crit engine.
    ("mlbb_franco", Front, "antique_cuirass", "immortality"),
    // AP drives repeated spell and passive packets. Sustained exposure makes channel safety valuable.
    ("mlbb_gord", Zone, "glowing_wand", "ice_queen_wand"),
    // Rounds and skills scale with attack. Sixth-round forced crit is a probe with host validation pending.
    ("mlbb_granger", Burst, "hunter_strike", "blade_of_despair"),
    // Dagger burst reads AP. Reward diving and returning, with a proc only if a basic lands.
    ("mlbb_gusion", Wizard, "genius_wand", "holy_crystal"),
    // Direct attacks and bounce paths are distinct. Do not multiply on-hit value by the visible bounce count.
    (
        "mlbb_hanabi",
        Speed,
        "corrosion_scythe",
        "demon_hunter_sword",
    ),
    // Attack drives Feast and Dash. A combat branch suppresses crit. Body and demon require separate event checks.
    ("mlbb_hanzo", Burst, "hunter_strike", "war_axe"),
    // AP and a capped HP term occur in spell damage. Multiple hits can support magic shred.
    ("mlbb_harley", Wizard, "genius_wand", "lightning_truncheon"),
    // Shuriken and Shadow use attack. Repeated weapon visuals are not proof of basic attacks.
    ("mlbb_hayabusa", Burst, "hunter_strike", "blade_of_despair"),
    // Attack and bonus attack drive skills. An out-of-combat opener can land before the burst sequence.
    (
        "mlbb_helcurt",
        Burst,
        "blade_of_the_heptaseas",
        "hunter_strike",
    ),
    // AP powers staff and ring. Health and time in contact matter. Do not import a mobile mana conversion.
    ("mlbb_hylos", Drain, "clock_of_destiny", "dominance_ice"),
    // Missile and shield-side attacks deal magic damage from physical defense. Magic damage alone is a poor AP signal.
    ("mlbb_johnson", Front, "thunder_belt", "antique_cuirass"),
    // Enhanced basic has attack and AP. AP and repeat magic skills support a weave path despite the Melee class.
    ("mlbb_julian", Combo, "genius_wand", "starlium_scythe"),
    // Lightwheel uses victim maximum HP with caps. Primary attack events are real. Extra marks from Staff need proof.
    (
        "mlbb_karrie",
        Speed,
        "corrosion_scythe",
        "demon_hunter_sword",
    ),
    // Attack drives skill hits. Dash mobility favors a short strong rotation over extended stationary basics.
    ("mlbb_lancelot", Burst, "hunter_strike", "blade_of_despair"),
    // Directed shots have an explicit crit roll. Protect range and uninterrupted primary hits.
    ("mlbb_layla", Crit, "haas_claws", "berserkers_fury"),
    // Lethal Shot reads attack. Finisher uses target missing HP. Native basic path exists but mobile crit conversion is unproven.
    (
        "mlbb_lesley",
        Burst,
        "blade_of_the_heptaseas",
        "blade_of_despair",
    ),
    // HP adds to enraged attacks. Roar uses AP and heals self for missing HP too. Genuine support hybrid.
    ("mlbb_minotaur", Guard, "flask_of_the_oasis", "oracle"),
    // Primary is a base attack. Secondary arrows need their own hit tests. Both crit and on-hit are plausible.
    ("mlbb_miya", Crit, "haas_claws", "berserkers_fury"),
    // Basic shots and skill damage are separate. Attack uptime and positioning matter. Test piercing events.
    (
        "mlbb_moskov",
        Speed,
        "corrosion_scythe",
        "demon_hunter_sword",
    ),
    // AP drives spells and passive recovery uses HP. Prioritize control uptime or a burst window.
    ("mlbb_nana", Wizard, "lightning_truncheon", "genius_wand"),
    // Attack drives rift packets. Model actual access to casts and resources, not an assumed haste-to-energy conversion.
    ("mlbb_nolan", Burst, "hunter_strike", "blade_of_despair"),
    // AP scales repeated small hits and the heavier projectile. Low opportunity for sustained close basics.
    (
        "mlbb_novaria",
        Wizard,
        "lightning_truncheon",
        "holy_crystal",
    ),
    // Attack ratios and shard count matter. Direct attacks are typed as basics. Check whether additional shards can proc.
    (
        "mlbb_obsidia",
        Speed,
        "corrosion_scythe",
        "demon_hunter_sword",
    ),
    // Skill chains and shields read attack. Haste and time alive matter more than attack speed.
    ("mlbb_paquito", Bruiser, "war_axe", "hunter_strike"),
    // Popol’s spear reads attack. Companion handling is separate. Never count Kupa’s hit as a second owner proc by default.
    (
        "mlbb_popol_kupa",
        Speed,
        "corrosion_scythe",
        "demon_hunter_sword",
    ),
    // Melee and Range tags coexist. Human attacks and wolf skill pressure favor different damage mixes.
    ("mlbb_roger", Weave, "war_axe", "corrosion_scythe"),
    // Multiple attack-scaled blade packets and burst. Reliable openings matter more than repeat crit.
    ("mlbb_saber", Burst, "hunter_strike", "blade_of_despair"),
    // Clone attacks can heal Sun through attack. Clone stats explicitly zero crit chance. Do not multiply owner gear by clone count.
    ("mlbb_sun", Speed, "corrosion_scythe", "demon_hunter_sword"),
    // Attack drives repeated burns and contact damage. Close basic uptime supports sticking power.
    ("mlbb_thamuz", Weave, "war_axe", "corrosion_scythe"),
    // Shield uses maximum HP and AP. Repeated magic damage and regeneration reward staying in contact.
    ("mlbb_uranus", Drain, "oracle", "clock_of_destiny"),
    // Multiple AP-driven fire hits can maintain slow and anti-heal. Verify burn ownership.
    ("mlbb_valir", Zone, "glowing_wand", "ice_queen_wand"),
    // Claw and follow-up scale with power. Guard events must be separated from owner skill hits.
    ("mlbb_vexana", Wizard, "lightning_truncheon", "genius_wand"),
    // Both attack and AP enter flame packets despite an AD tag. Armor body is separate. Verify actual skill hit types.
    ("mlbb_xborg", Vamp, "war_axe", "bloodlust_axe"),
    // Strike chain has high attack ratios. Domain timing and survivability decide whether he finishes a duel.
    ("mlbb_yin", Bruiser, "hunter_strike", "war_axe"),
    // Attack scaling on skills and combined hits. Survival through the multi-hit sequence is valuable.
    ("mlbb_yu_zhong", Vamp, "war_axe", "bloodlust_axe"),
    // Spawn inherits fractions of HP and AP. Skill power is real. Owner attack speed and proc transfer need separate proof.
    ("mlbb_zhask", Wizard, "genius_wand", "holy_crystal"),
];
