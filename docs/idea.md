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
- What makes it a game (2026-12-29, "Build the loop"): families need water, bread and work, from wells, mills and markets the player places, which reach as far as people walk along the roads. A town that is served well grows, and one that is not empties. The chapel and the guildhall are earned and placed by the player. No money, trade or seasons until that is fun by itself. "I don't want a completely peaceful builder".
- Rivers, hills and bridges are wanted, after the needs (2026-12-29).

## Open

- Whether money, trade, defense or seasons come on top of the needs.
- What goes on pressing a town that is served well. As it is, one that has what it needs stands still in peace: families leave when it grows to a village or a town and wants more, and when a road or a building is taken away. Tried in the review: a mill that stands still for a while now and then, which makes spare mills, and where they stand, worth having. Others: fire, a bad harvest.
- The numbers and the finer rules of the needs, which were the agent's choices, to be judged by playing: in a hamlet a house keeps one family with water, two with bread, and as many as it has room for with work, when it also grows; from 30 families it is a village, where a house without bread empties, and from 80 a town, where one without work does; a third floor is for those by a chapel; a cottage feeds itself from its garden, which is what a footpath is good for; a well serves 30 families, a mill 70, a market 50 and a guildhall 120; buildings cost nothing but their ground; a home in the way of one goes, after a warning; and an empty house falls down.
- Whether the guildhall should give something a market cannot: now it is a large market.
- The rest of how roads are drawn, which were the agent's choices: one bend to a road; a road costs nothing; and `Remove` is a fourth card the owner did not ask for. A road cannot be drawn through a crossing in one go: it is ended on the crossing and begun again.
- What the size of a road changes: a street is a third quicker to walk than a path, so what stands by one reaches farther, and a path has low, wide houses, much thatch, cottages and barns, where a street has narrow, high ones with tiles and slates, and shops.
- Whether people are seen, and whether each is simulated or only drawn.
- How big a town gets. It decides how shadows are done: see `AGENTS.md`.
- The river, which was the agent's choice (2026-12-29, after "you can also work on land section though if you would like"): one to a town, made by chance and never drawn by the player, which asks for a bridge and takes ground, and costs nothing besides. Whether it should be worth more, a watermill or fish.
- Hills. They change more than the river did: roads and houses are flat and stand at one height, and so do the ink, the shadows and the place under the pointer. To settle first is what they are for: ground that cannot be built on, a slower walk uphill, or only a sight.
- Alone or together.
- Whether the page is part of the game: borders that fill as the town grows, creatures in the margins, a page a year.

## Built

- 2026-12-29: a hamlet of seven houses on a green, and a view that moves, turns and zooms. The houses, trees and ground are the engine's ink toy's.
- 2026-12-29: roads drawn with the mouse, by a drag or a click at each corner, in three sizes from a build menu; they snap to one another, cross and join; a house comes to a free plot beside one every 0.8 s; and a road can be removed. The green is three times as wide, with trees here and there that are cut down where a road or a house comes.
- 2026-12-29: roads with a bend. They cross, join and are cut like straight ones, and houses stand along them on both sides.
- 2026-12-29: seven distinctive buildings, a guildhall, a townhouse, a chapel, a shop, a cottage, a barn and a windmill whose sails turn, and homes put together by code of about 180 shapes: three widths, one to three floors, three forms of roof in five covers, six ground floors and six upper ones, with wings, lean-tos, turrets, bays, dormers, chimneys and small things where there is room. Every part was made for its places, so what goes with what is a rule in `house_view.rs`. A house looks at its neighbors: of six throws the one least like them is built.
- 2026-12-29: families and their needs, five buildings the player places, a count of families and a line of advice at the top of the page, marks over houses that lack something, and what a building would do told before it is placed.
- 2026-12-29: a river that winds over the green, with a bank on either side to build on, and a bridge wherever a road crosses it: walls of stone for a lane or a high street, a rail of oak for a footpath.
