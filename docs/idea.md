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

## Open

- What the player does first, and what makes it a game: building freely, or needs, money, trade, defense, seasons.
- The rest of how roads are drawn, which were the agent's choices: one bend to a road; a road costs nothing; and `Remove` is a fourth card the owner did not ask for. A road cannot be drawn through a crossing in one go: it is ended on the crossing and begun again.
- What the size of a road changes besides its width and which houses come: now a path has low, wide houses, much thatch, cottages, barns and windmills, and a high street narrow, high ones with tiles and slates, shops and the guildhall.
- Which buildings there are and when they come: a chapel from about 22 houses and a guildhall from about 14, by themselves, were the agent's choice. Whether the player places the great ones.
- Whether people are seen, and whether each is simulated or only drawn.
- How big a town gets. It decides how shadows are done: see `AGENTS.md`.
- Hills and rivers, or flat land.
- Alone or together.
- Whether the page is part of the game: borders that fill as the town grows, creatures in the margins, a page a year.

## Built

- 2026-12-29: a hamlet of seven houses on a green, and a view that moves, turns and zooms. The houses, trees and ground are the engine's ink toy's.
- 2026-12-29: roads drawn with the mouse, by a drag or a click at each corner, in three sizes from a build menu; they snap to one another, cross and join; a house comes to a free plot beside one every 0.8 s; and a road can be removed. The green is three times as wide, with trees here and there that are cut down where a road or a house comes.
- 2026-12-29: roads with a bend. They cross, join and are cut like straight ones, and houses stand along them on both sides.
- 2026-12-29: seven distinctive buildings, a guildhall, a townhouse, a chapel, a shop, a cottage, a barn and a windmill whose sails turn, and homes put together by code of about 180 shapes: three widths, one to three floors, three forms of roof in five covers, six ground floors and six upper ones, with wings, lean-tos, turrets, bays, dormers, chimneys and small things where there is room. Every part was made for its places, so what goes with what is a rule in `house_view.rs`. A house looks at its neighbors: of six throws the one least like them is built.
