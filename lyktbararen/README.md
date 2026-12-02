# Lyktbäraren

![Skärmdump från Lyktbäraren](docs/screenshot.jpg)

Ett stämningsfullt isometriskt pussel- och utforskningsspel i 3D. Du är en ensam utforskare med en glödande lykta på svävande, mossbelagda stenruiner med vattenfall.

Hela spelet är en enda HTML-fil, `index.html` (ca 105 kB). Three.js r160 laddas från ett CDN (jsDelivr) via en importmap, så det behöver internet första gången. Inga andra externa filer används: all geometri byggs av Three.js-primitiver, texturer ritas på canvas och alla ljud syntetiseras med Web Audio.

Designen bygger på ett designdokument och konceptbilder (svävande ruiner, turkos dimma, varmt bärnstensfärgat lyktljus och självlysande mossa).

## Starta

- **Enklast:** öppna `index.html` i Chrome, Edge eller Firefox.
- **Eller via en lokal webbserver:** `npx http-server lyktbararen` och gå till `http://localhost:8080`.

## Så spelar du

Tänd de tre runpelarna med lyktan på varje bana. Då vaknar portalen, och du går in i den för att nå nästa bana.

1. **Mossbron.** Tänd tre pelare och lär dig styrningen.
2. **Den sovande bron.** Knuffa ett stenblock på en tryckplatta för att höja en dold bro. Bron står bara kvar så länge något tungt vilar på plattan.
3. **Den svävande stenen.** En rörlig plattform bär dig över avgrunden, och det finns ett längre blockpussel.

Framsteg sparas i webbläsaren (localStorage). Startskärmen har knappen **Fortsätt**.

## Styrning

| Indata | Gör |
|---|---|
| WASD eller piltangenter | Gå. Följer den isometriska kameran, så W går uppåt på skärmen. |
| Klicka / tryck | Gå dit (med vägsökning). |
| Klicka / tryck på en pelare | Gå dit och tänd den. |
| Klicka / tryck på ett block | Gå bakom blocket och knuffa. |
| E eller mellanslag | Tänd pelare eller knuffa block. |
| Gå in i ett block | Knuffar blocket. |
| R | Börja om banan. |
| M | Ljud av/på. |
| N | Musik av/på. |

På pekskärm trycker du på pratbubblan för att utföra åtgärden.

## Kod

En `<script type="module">` delad i avsnitt:

| Avsnitt | Innehåll |
|---|---|
| CONFIG | Konstanter, palett och nivåkartorna som 2D-strängmatriser |
| AUDIO | Syntetiserade ljud och generativ musik (Web Audio). Musiken får fler lager för varje tänd runpelare. |
| ASSETS | Canvas-texturer: sprucken sten, mossa, berg, runristningar (med emissiva kartor), vatten, moln och himmel |
| WORLD | Nivågeneratorn: öar, broar, vattenfall, pelare, portal, plattor, block, dolda broar, rörliga plattformar, fjärran öar och dimma |
| PLAYER | Utforskaren med kappa, ryggsäck och pendlande lykta (med skuggor) |
| INPUT | Tangentbord, mus och beröring |
| UI | Gränssnitt |
| GAME/LOOP | Klampad delta-tid, kollision, interaktion, banbyten och kameraföljning |
| PARTICLES | Ljussporer, eldflugor och gnistor i shaders |

### Nivåkartor

Banorna är kartor i `CONFIG.levels`:

| Tecken | Betydelse |
|---|---|
| `.` | Tomrum |
| `#` | Sten |
| `,` | Mossig sten |
| `=` | Bro |
| `h` | Dold bro (höjs när alla tryckplattor är nedtryckta) |
| `w` | Vattenpöl (rinner ut i vattenfall vid kanten) |
| `R` | Runpelare |
| `T` | Ruinpelare |
| `P` | Tryckplatta |
| `B` | Stenblock |
| `O` | Portal |
| `S` | Start |

Rörliga plattformar anges per bana:

```
moving: [{ a: [col, row], b: [col, row], speed, wait }]
```

## Tester

`test/play.js` spelar igenom alla tre banor med Playwright (klicka-för-att-gå, tända pelare, knuffa block, åka plattformen, gå in i portalen) och kontrollerar tangentbordsstyrningen. Testet använder felsöknings-API:t `window.__lykt`, där `step(n)` stegar simuleringen utan att vänta på realtid.

```
node lyktbararen/test/play.js
```

Utan internet: installera `three@0.160.0` med npm och peka ut den med `THREE_DIR=.../node_modules/three`.
