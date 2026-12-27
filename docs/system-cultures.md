# Bidding systems and the countries that made them

Every bidding engine must choose which system books to ship. In `pons`, those
choices reflect an observation by jdh8 about national bidding standards, his
own path through them, and what both mean for the engine.

## 1. Systems and national character

jdh8's observation began with the United States and France, and travels
surprisingly far from there.

| Country | Standard | Who decides | Resemblance |
| --- | --- | --- | --- |
| United States | 2/1 game forcing | Books, polls | Federal, by vote |
| France | SEF | FFB | National curriculum |
| Britain | Acol | No one | Unwritten constitution |
| Poland | Wspólny Język | Jassem, then pairs | Common tongue, dialects |
| Netherlands | Biedermeijer | Tiered books | Orderly, pragmatic |
| Germany | Forum D | DBV | Industrial norm |
| Taiwan | Precision | Export results | Standard by export |

American 2/1 game forcing is federal: no central authority defines "official"
2/1; it spread through books such as Max Hardy's and Mike Lawrence's, and
everybody plays it anyway. The ACBL's one codified card, SAYC (Standard
American Yellow Card), is Standard American, not 2/1, and serves mostly casual
and online partnerships. The nearest written 2/1 is Bridge World Standard,
decided by polling experts and the magazine's readers (1968, 1984, 1994, 2001,
2017): a standard settled by vote.

France is centralised: the French federation (FFB) publishes SEF (Système
d'Enseignement Français) as one official teaching system in a single small
book, revised from its 2018 edition to a 2024 edition, like a national
curriculum. Britain runs Acol on an unwritten constitution. Named after the
Acol Bridge Club on Acol Road in London NW6, where it originated in the early
1930s (Terence Reese credits Maurice Harrison-Gray, Jack Marx and S. J. "Skid"
Simon), it has no governing body and no single publication containing
"official" Acol.

Poland's Wspólny Język literally means "Common Language". Krzysztof Jassem
wrote the standard descriptions (WJ 2005; later *Polish Club 2020: Expert*), a
common tongue everyone extends with a private dialect, including jdh8's
[Strawberry Polish Club](https://polish.club/). The Netherlands' Biedermeijer
is orderly and pragmatic: one standard in three colour-coded tiers, Groen
(green, beginners), Blauw (blue) and Rood (red, competitive), aligned with
Berry Westra's teaching books. The German federation (DBV) issues its
association system as Forum D 2012 and Forum D Plus 2015; it sounds like an
industrial norm and is versioned like one.

Taiwan's Precision, developed in 1969 for shipping magnate C. C. Wei with Alan
Truscott, made its name when the Taiwan team finished second in the 1969
Bermuda Bowl and reached the final again in 1970: a standard by export success
rather than by decree.

This is a caricature, not sociology.

## 2. jdh8's path

jdh8 learned bridge at Taipei Municipal Jianguo High School's bridge club
(2009-2011). His mentor was a program: Wbridge5, Yves Costel's free French
engine, which had just won the World Computer-Bridge Championship in 2005, 2007
and 2008 (it won again in 2016, 2017 and 2018). He met SEF-style French
five-card majors early, from a robot, and owns the 2018 SEF book purely as a
collector's item.

He played only natural systems for more than a decade. In 2022 he read Jan Eric
Larsson's *Good, Better, Best: A comparison of bridge bidding systems and
conventions by computer simulation* (Master Point Press, 2021). Larsson matches
systems by computer over thousands of 24-board IMP matches; his results show
systems with a forcing 1♣ generally outperforming natural ones. That evidence
turned jdh8 toward forcing clubs. He chose Polish Club as the closest to what a
natural-system player already knows and wrote Strawberry Polish Club. (The same
account is on polish.club's author page; it is repeated here because the two
projects have very different readers.)

So: taught by a French engine, convinced by a Swedish simulation, author of a
Polish system, and maintainer of an engine whose default book is American 2/1.

## 3. What this means for pons

A codified system is a specification. `Agreements::bws()` was built section by
section from the public BWS 2017 text, with a recorded hole where it is silent
([bws-2017.md](bws-2017.md)). `strawberry()` follows the pages of polish.club
([strawberry.md](strawberry.md)). The default `american()` 2/1 has no such
text: each agreement had to be chosen and measured.

Larsson's method is the ancestor of the book lab: `pons` prices an agreement in
a system book by A/B simulation, and a verdict is evidence for the book
([book-lab.md](book-lab.md)). The engine jdh8 hoped for when reading the book
now runs those experiments.

Wbridge5 remains a reference engine: the public ladder in
[archive/open-source-bidder-survey.md](archive/open-source-bidder-survey.md)
anchors other engines against it, including a Wbridge5 row playing an SEF card.
Its 2016-2018 titles were won by a version boosted by choosing a better random
seed (Ventos, Costel, Teytaud and Thépaut, "Boosting a Bridge Artificial
Intelligence"), not by a new learned bidder: a small kinship with `pons`'s rule
of an authored book plus knobs with no learned weights.

No SEF book is planned. If one were ever written it would suit the book lab
well: the text is explicit, and a book with its own factory is its own control.

## Sources

- Jan Eric Larsson, *Good, Better, Best: A comparison of bridge bidding systems
  and conventions by computer simulation*, Master Point Press, 2021, ISBN
  978-1771402415
- Krzysztof Jassem, *Polish Club 2020: Expert*, translated by Tomek Brus, ISBN
  978-1771402248
- Fédération Française de Bridge, *SEF: Système d'Enseignement Français*, 2018
  edition, ISBN 978-2919526062
- Bridge World Standard: <https://bridgeworld.com/bridge-world-standard>
- Wikipedia: [Computer bridge](https://en.wikipedia.org/wiki/Computer_bridge)
  (championship winners), [Acol](https://en.wikipedia.org/wiki/Acol),
  [Polish Club](https://en.wikipedia.org/wiki/Polish_Club),
  [Precision Club](https://en.wikipedia.org/wiki/Precision_Club),
  [Standard American](https://en.wikipedia.org/wiki/Standard_American)
- V. Ventos, Y. Costel, O. Teytaud, S. Thépaut, "Boosting a Bridge
  Artificial Intelligence" (seed selection for Wbridge5); summarised in
  "Bridge: New challenge for artificial intelligence", *Revue d'Intelligence
  Artificielle* 31, DOI 10.3166/RIA.31.249-279
- Deutscher Bridge-Verband, Forum D 2012 and Forum D Plus 2015 teaching
  material: <https://www.bridge-verband.de/>
- Biedermeijer tiers: <https://www.bridgecoach.nl/biedemeijer-groen/>,
  <https://www.bridgecoach.nl/biedermeijer-blauw/>
- FFB, "SEF 2024" announcement (the 2018 edition's successor), *L'As de
  Trèfle*, January 2024
