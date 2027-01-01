# Inkstead: the idea

What the owner has said the game is, and what is still open. Add to it as things are decided, with the date.

## Decided

- A city builder in the vein of Cities: Skylines, set in a medieval world, in 3D (2026-12-27). Its name, art and content are its own, not that game's.
- The look is an illuminated manuscript in 3D: ink lines over thin washes of color, on a parchment page (tried on 2026-12-28, the name chosen for it on 2026-12-29).
- All lines stay on houses however far the view is, and trees have partial lines far off (2026-12-28).
- Not for phones, and a browser can be given up if it has to be (2026-12-28).
- The name is Inkstead (2026-12-29).
- The player draws the roads and houses grow beside them by themselves, as in Cities: Skylines (2026-12-29). A build menu has three sizes of road to begin with, to be iterated on.
- Roads can curve, and the buildings are to be more distinctive, like the first manuscript test buildings (2026-12-29).
- Houses are made by code to look unique, of shapes that go by how much room there is, and not by AI (2026-12-29).
- Judged by the owner in the window (2026-12-29): the build menu feels good, bending a road with the mouse feels natural, and a road drawn through houses pulls them down, after its warning in red, and is not refused.
- Judged by the owner in the window (2026-12-30, some four minutes and 43 families): building feels good and intuitive. Houses come a little fast, which is right if towns get big and growth slows farther along. It does slow, in towns played by the computer: some 65 to 75 families in the first five minutes, and 14 to 24 in the five up to the 25th. That comes of needs and ground and not of `house_every`, which is the same in a hamlet and a town: at 2.4 s for 1.2 those towns grew about as big as fast, so it can be set by feel alone. Left as it was.
- Gold (2026-12-30): "as the town grows you also have to manage more things. aka cosmetic looks becomes a thing ect. so we should have gold aka money for buildings roads ect. that doesn't really break the working "peacefully" right now it just slows down so to speak", and nobody is lost "yet for anything other then removing" homes. The agent proposed how, and the owner answered "whatever you think is great": families pay a little each minute, more with water, bread, work and a prettier street; roads, fields and buildings cost, each further building of a kind more than the last; an empty purse only means waiting, with no debt and no upkeep; what is removed gives half back, or all of it just after; whoever has come stays; and a house's third floor wants a prettier street besides a chapel.
- What makes it a game (2026-12-29, "Build the loop"): families need water, bread and work, from wells, mills and markets the player places, which reach as far as people walk along the roads. A town that is served well grows, and one that is not empties. The chapel and the guildhall are earned and placed by the player. No money, trade or seasons until that is fun by itself (gold came on 2026-12-30, below). "I don't want a completely peaceful builder".
- Rivers, hills and bridges are wanted, after the needs (2026-12-29).
- The good things come first and the bad things after (2026-12-29): "while i want think like stoppages, maybe pestilence, robbers, ect long term, lets work on the "happy" path / peaceful stuff first. once all the "good" things are built, we can add the "bad" things to make gameplay be more intentional / have a challenge". Nothing that harms a town is built until the owner says so.
- The good things, a list the agent made and the owner sent it to build in full that night, people first (2026-12-29): people in the streets, farms and food, squares and gardens, a page that fills in, hills, and along the way saving, stopping time and having it go faster, and sound.
- The look of the menu Esc opens (2026-12-31): the illuminated page, picked from two mockups. Built the same day in `src/esc_menu.rs`; not seen in the window yet.
- Buildings go up slowly, and are drawn in ink before they have color (2026-12-31): "the buildings should build more slowly and have the "ink drawing" before having color". How was the agent's choice, to be judged in the window: six seconds for 0.8, `build_time`; ink for a little under half of it, then a thin wash and the whole color, a piece at a time; a building gives nothing until it is painted, as before; and a floor more takes four seconds, on a house that keeps its color below. Houses are begun as often as before.

## Open

- Whether trade, defense or seasons come on top of the needs and gold.
- What late gold is for. Played by programs, gold holds a town back between about its 5th and 25th minute; after that a dense town has little left to buy, since the next guildhall waits for families, and by 45 minutes some 13,000 lie in the purse. Something large to save for, or that never ends, is the owner's to choose.
- The prices and what families pay, `[gold]` in `tuning.toml`, the agent's choices, to be judged by playing. That all gold comes back within 20 seconds, and that whoever has come stays, lets a comfort be lent to a street for nothing; left so, since it hurts nobody.
- What goes on pressing a town that is served well. As it is, one that has what it needs stands still in peace, and nobody leaves one that has not: its families pay less and no more come. Tried in the review: a mill that stands still for a while now and then, which makes spare mills, and where they stand, worth having. Others: fire, a bad harvest.
- The numbers and the finer rules of the needs, which were the agent's choices, to be judged by playing: in a hamlet one family comes to a house with water, two with bread, and as many as it has room for with work, when it also grows; from 30 families it is a village, where nobody new comes to a house without bread, and from 80 a town, where nobody does to one without work; a third floor is for those by a chapel in a better street; a cottage feeds itself from its garden, which is what a footpath is good for; a well serves 30 families, a windmill 20 by itself and up to 70 with fields, a market 50, a smithy 60 and a guildhall 120; a home in the way of one goes, after a warning; and an empty house falls down.
- Whether the guildhall gives enough that a market cannot: it is a large market, and since the night of 2026-12-29 it also counts as a kind of comfort, which was the agent's choice.
- The rest of how roads are drawn, which were the agent's choices: one bend to a road; and `Remove` is a fourth card the owner did not ask for. A road cannot be drawn through a crossing in one go: it is ended on the crossing and begun again.
- What the size of a road changes: a street is a third quicker to walk than a path, so what stands by one reaches farther, and a path has low, wide houses, much thatch, cottages and barns, where a street has narrow, high ones with tiles and slates, and shops.
- How big a town gets. It decides how shadows are done: see `AGENTS.md`.
- The river, which was the agent's choice (2026-12-29, after "you can also work on land section though if you would like"): one to a town, made by chance and never drawn by the player, which asks for a bridge and takes ground, and costs nothing besides: a bridge is no dearer than the road. It is worth a watermill and a fishery since the same night.
- All that the good things are, which were the agent's choices in a night when the owner asked for no questions, to be judged by playing:
  - People are only drawn, and no rule hangs on them. About as many are out as there are families, 220 at the most.
  - Fields are drawn out by hand in squares, and their grain feeds the mills. The crops' year of five minutes is only a sight: there are no seasons and no bad harvest.
  - Hills are ground nothing stands on and no road climbs, a foot for a quarry and wind for a mill. They cannot be walked up.
  - The river has a watermill, which wants fields and feeds the most, and a fishery, which wants none and feeds few.
  - A comfort in reach gives a house room for one family more, two kinds for two and four kinds for three. None is needed, and when one is taken down those it had room for stay.
  - The border is whole at 260 families, and never fades when some leave. The pictures are of a village, a hundred squares of field, a bridge, a chapel, a town and a guildhall.
  - Grain goes to the older mills first, so that nothing new takes bread from anybody. Mills, markets and smithies reach farther than at first, after towns played by the computer stood still for want of them: the page's advice alone now leads to some 190 to 215 families in an hour, where it led to 80, and a player who builds densely to some 300.
  - Time stops, or goes two or four times as fast. The town is kept each minute.
- The sounds: nobody has listened to any of them. `cargo sim sound --page` makes a page to hear each and mark it. The murmur of a town wants a recording.
- Alone or together.

## Built

- 2026-12-29: a hamlet of seven houses on a green, and a view that moves, turns and zooms. The houses, trees and ground are the engine's ink toy's.
- 2026-12-29: roads drawn with the mouse, by a drag or a click at each corner, in three sizes from a build menu; they snap to one another, cross and join; a house comes to a free plot beside one every 0.8 s; and a road can be removed. The green is three times as wide, with trees here and there that are cut down where a road or a house comes.
- 2026-12-29: roads with a bend. They cross, join and are cut like straight ones, and houses stand along them on both sides.
- 2026-12-29: seven distinctive buildings, a guildhall, a townhouse, a chapel, a shop, a cottage, a barn and a windmill whose sails turn, and homes put together by code of about 180 shapes: three widths, one to three floors, three forms of roof in five covers, six ground floors and six upper ones, with wings, lean-tos, turrets, bays, dormers, chimneys and small things where there is room. Every part was made for its places, so what goes with what is a rule in `house_view.rs`. A house looks at its neighbors: of six throws the one least like them is built.
- 2026-12-29: families and their needs, five buildings the player places, a count of families and a line of advice at the top of the page, marks over houses that lack something, and what a building would do told before it is placed.
- 2026-12-29: a river that winds over the green, with a bank on either side to build on, and a bridge wherever a road crosses it: walls of stone for a lane or a high street, a rail of oak for a footpath.
- 2026-12-29, in the night: the whole list of good things above. People, carts, animals and boats; fields, a watermill, a fishery, a smithy and a quarry; hills; a square, a garden, an orchard, an inn and a stone cross; a painted border with six pictures and six beasts; two tunes and some twenty sounds; saving, stopping and hurrying time; and a build menu in four leaves.
- 2026-12-30: gold, from what families pay, with a price on every card, what a thing costs and brings told before it is placed, and nobody leaving any more.
