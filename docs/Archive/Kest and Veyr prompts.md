[[Kest and Veyr|Sketchbook]]  /  [[Character studio.canvas|Character studio]]  /  [[Art review log]]    #reference

# Kest and Veyr prompts

## Model and camera notes

The [editable Blender study](Media/Kest%20and%20Veyr/The%20thief%20and%20the%20Storm%20King.blend) contains three scenes. Open it in Blender and press **F12** for the shaded view. These are inspection renders made with Blender 5.2.2. The palette texture is packed.

- **01 · The pair** contains the [[Character direction|scarf rogue]] that was playable then (his model is in git at `d0b9282`), copied into a new scene, plus the original Veyr blockout built for this study. Both figures turn once over frames 0–119 at 24 fps. Frames 0, 30, 60 and 90 give the four main views. The [turntable](Media/Kest%20and%20Veyr/Kest%20and%20Veyr%20turntable.mp4) uses this scene. Kest plays his existing idle. Veyr has separate pieces for the crown, hand, cuff, collar and shoulders.
- **02 · From the game camera** uses the orthographic direction and 192-unit view width in [the camera code](../../src/rendering/plugin.rs). The ten-unit paving is a studio floor. The static Kest poses sample Idle at frame 6, Dash at 27 and Flip at 26. The dark wraps and steady-state [blade roll](../../src/rendering/blades.rs) are study adjustments. Veyr has a separate fist, pointing and open-hand pose. Each is editable. No combat logic is attached. Set the output to 640 × 360 or 480 × 270. The [[Archive/Media/Kest and Veyr/The duel in silhouette.png|silhouette check]] uses an ink override, a blank backdrop and no floor.
- **03 · Mantle colors** keeps Kest, the light, Veyr's pose and the glove fixed. Compare the three cloth and stone ramps against the [[Palette library|palette]]. Sample the chips under the figures, as local shading changes the colors of the facets.
- **Limits** · The model uses a studio shader. Game outlines, eye streak, pixel snapping, the timing of the blade roll and hit flashes must be judged in the game. The poses demonstrate the intended shapes. They do not measure reaction times, hitboxes or dodge windows.

## Drawing prompts

The built-in image generation tool made the drawings below. The Blender geometry, turntable, camera checks and color study are separate 3D work. Inputs are in the order used. Earlier passes are preserved to make the two continuity corrections reproducible.

### Kest · Three guards

**Drawing** · [[Archive/Media/Kest and Veyr/Kest - three guards.png|Open sheet]]

**Inputs** · [[Archive/player-concepts/scarf/bloodthorn-ashen.png|1 · bloodthorn-ashen]] · [[Archive/player-concepts/scarf/angles.png|2 · angles]]

> [!example]- Original prompt
> ```text
> Use case: stylized-concept. A fresh, beautifully drawn production SKETCH sheet for the original isometric roguelite Relentless Revenge. KEST, one athletic young adult male rooftop thief. Landscape 3:2. Reference image 1 defines the exact hero, proportion and weapons. Reference 2 shows the same playable model from above. Translate it to loose, expressive brush-pen and angular graphite on a clean pale cool blue-gray drawing surface, subtle construction strokes and strategic opaque flat ink shapes, rich near-black shadows and small touches of faded carmine and ice blue. Strong hand-drawn gesture and economy, with graphic shapes that can translate to a sprite. Let it look like a master character designer thinking on paper. No pixelation in this sheet.
>
> Show three distinct full-length early outfit options for THE SAME character in one row, evenly scaled at about six heads, boots and both blade tips in frame and a little breathing room between figures. All nearly facing us so their weapons do not swap. A few faint search lines around the hands. Add a slim bottom strip of three small solid ink silhouette studies of quick movement, one under each design. No type, lettering, numerals or decorative layout, no environment.
> LEFT: The existing playable model. Short dark spiky hair, slack shoulders, sleepy low guard, soot-gray baggy sports hoodie with hood down, ivory hand wraps, tapered joggers, visible ankles and dark low sneakers. Torn short wine-red scarf tossed sideways.
> MIDDLE: Sharper sprinter's wedge, poised on the front foot ready to dart. Same clothes but a cropped boxy pullover with high rolled elbows, no trailing cloth at the neck, red lining only inside the raised collar, matching deep red band tucked at the right wrist, narrower ankles. Lean and a little feral.
> RIGHT: A grounded low wide stance, oversized rounded upper sleeves and gathered joggers, wine-red neck cloth tucked close, both forearms from wrist to elbow blackened like a long angular ink stain with a single hairline frozen-blue fracture. Visible bare fingertips. No big armor. Same shoes.
> ILLUSTRATE THESE INVARIANTS EXACTLY. Each face solid pitch black in shadow under messy nearly black hair. No visible mouth, nose or pale lock. Only one thin, slanted, projecting cyan glint at eye height. Each man carries TWO broad matching hooked fighting daggers exactly as ref 1, lowered away from legs. One in EACH closed hand. His own right hand on viewer LEFT holds black steel with a vermilion channel, his own left on viewer RIGHT holds steel with a frost-white outer bevel. No sheath or straight sword. Delicate pale cuts in charcoal. No tan, beige, sand, gold, medieval tunic, belts, hood up, cape, jewelry, sparks, additional characters, logos or watermark.
> ```

### Veyr · Three kings

**Drawing** · [[Archive/Media/Kest and Veyr/Veyr - three kings.png|Open sheet]]

**Inputs** · [[Game/Media/The Pit/Boss lineup.png|1 · Boss lineup]] · [[Game/Media/The Pit/The dive.png|2 · The dive]]

> [!example]- Original prompt
> ```text
> Use case: stylized-concept. Original isometric roguelite character development. One landscape 3:2 PRE-PRODUCTION SKETCH SHEET in exploratory angular graphite, loose black brush pen, rich opaque ink pools and dry cool violet marker, restrained dots of glowing amber. Clean very pale cool blue-gray drawing surface, a few lively search strokes still visible. Hand of a master game concept designer, graphic angular masses and crisp negative shapes that reduce to readable pixels. No prose or labels.
> Reference 1 ONLY the human king at bottom right, reference 2 ONLY the older man on top right with silver swept hair. Build three dramatically different full-body silhouette options of this same human antagonist, VEYR. Ignore every other character and scenery. He tears pieces of conquered kingdoms out of the world and suspends them over his throne. Pose like a ruler who can lift a fortress by closing a fist. Keep swept silver hair, stern clean-shaven middle-aged face with a strong nose, cool umber skin, heavy dark plum robe, charcoal boots, a broken black crown with a missing central tooth, ONE monumental pitch black faceted glass gauntlet with a single forked amber seam on his own RIGHT hand on viewer LEFT, and his other hand a normal unarmored bare human hand. No other weapons.
> Exactly three similarly tall full figures across the page, strong variation in MASS and proportion. All face almost forward. Draw every boot, all fingers and the entire crown, with generous gutters, loose short ground scribbles. Below each a smaller flat black silhouette thumbnail of the same idea.
> LEFT The court king. Narrow and very tall, impossibly high two-point turned-up collar, long heavy plum mantle makes a clean triangle down to the ground. Thin sharply sloped broken crown. Giant dark gauntlet held out palm up with curling fingers, as if he is weighing a city.
> CENTER The fortress. A striking, broad top-heavy inverted triangle. A blunt horizontal shoulder mantle made of THREE huge simple cut planes of nearly black violet like a shattered aqueduct arch that frames his white hair, with a square missing wedge above the head. Low blocky broken crown. Small waist, dark legs separated, heavy feet. His bare hand behind his back. His enormous articulated right hand hangs open as low as his knee, held clear of the body with angular fingers and a visible gap. An unforgettable graphic silhouette built of a few giant shapes, no literal towers.
> RIGHT The usurper. Exposed sinewy bare left arm, narrow body thrown off balance by a huge single right shoulder and forearm of volcanic glass, diagonal short wrapped mantle blowing to one side, tall split swept-back crown. Right fist folded in close above his hip. He leans as if the stolen power weighs too much. Exaggerate the asymmetry.
> Sharp, poised, frighteningly human. Keep the angular crown distinct from the white hair. No skull, horned helmet, glowing eyes, angel wings, spikes everywhere, fur, chains, gems, ornate trim, floating fragments, gold armor, weapons, fire, sandy tones, backgrounds, logos, type or additional people.
> ```

### Kest · Stolen motion

**Drawing** · [[Archive/Media/Kest and Veyr/Kest - stolen motion.png|Open sheet]]

**Inputs** · [[Archive/Media/Kest and Veyr/Kest - three guards.png|1 · Kest - three guards]] · [[Archive/player-concepts/scarf/bloodthorn-ashen.png|2 · bloodthorn-ashen]] · [[Archive/player-concepts/scarf/angles.png|3 · angles]]

> [!example]- Original prompt
> ```text
> Use case: stylized-concept. A fresh, extremely lively game character MOVEMENT and power progression sketch sheet for the thief in reference 1 at LEFT. Reference 2 gives the exact two weapon designs. Reference 3 is the in-game camera and head scale. Draw the hero at roughly 4.5 to 5 heads tall with a slightly large graphic spiky head, agile young adult, not a child, not lanky. Same velvety black brush, graphite search lines, flat chunky charcoal shadow masses and cool marker on clean pale blue-grey as reference 1. Emphasize strong believable body mechanics. A few faint lines where the artist felt out an arc. Landscape 3:2, attractive open sketchbook arrangement with FOUR clearly separated whole body gesture drawings ONLY, in two rows of two. Give exceptional attention to the silhouette, weight and the two knives. No lettering. No boxes.
> Top left, BREATH. In-game slightly elevated front three-quarter view. He is exhausted, head drooping almost to his chest, shoulders rounded, elbows and knees soft, arms limp at his sides, both daggers point down and out away from his shoes. Both wrists in ivory wraps.
> Top right, STEAL. He pulls back with a sudden jolt of surprise, looking down at his right hand as the wrist wraps turn obsidian black, one tiny pale cyan angular fracture to the red-channel blade. Other forearm still fully ivory. Feet braced wide and both blades in view.
> Bottom left, RUSH. A daring horizontal sprint to the right, almost parallel to the floor, near shoulder leading, one knee way up, rear leg extended, arms swept back but separated at different angles with one knife each and a short torn scarf flying behind. Both forearms ink black. No electricity.
> Bottom right, LAND. Camera a little above him. Dropped low into a balanced, athletic, wide three-point landing, one foot forward, one knee deeply bent and arms out wide like a bird of prey. His steel tips scrape the stone with one small broken fork of ice blue running along the black forearms, eyes up. A few dry shadow strokes ground the feet.
> IN EVERY DRAWING keep exactly the same charcoal hoodie with drawstrings and rolled-up sleeves, dark tapered joggers, bare ankle gap, low sneakers, short deep red scarf. Only the wrapped forearms darken. Face fully shadowed pitch black with one single razor-thin pale blue eye streak. Visible bare fingers, no glowing palms. His own right hand (viewer left in front view) always grips Bloodthorn, wide dark curved dagger with a scarlet channel. His left grips Ashen, matching broad hooked dagger with a pale icy bevel. Keep both cutting edges distinct. No extra limbs, no floating weapons, no full swords, no chest armor, no light hair, no costume swap. No opponent, no particles, no huge FX, no scene, no signature, no titles.
> ```

### Veyr · The last reach

**Drawing** · [[Archive/Media/Kest and Veyr/Veyr - the last reach.png|Open sheet]]

**Inputs** · [[Archive/Media/Kest and Veyr/Veyr - three kings.png|1 · Veyr - three kings]] · [[Archive/Media/Kest and Veyr/Kest - three guards.png|2 · Kest - three guards]]

> [!example]- Original prompt
> ```text
> Use case: stylized-concept. Original isometric boss design, one wide 3:2 production sketch sheet. Reference 1 is the KING. Develop specifically the MIDDLE man with the sideways fortress shoulders. Reference 2 is ONLY the loose graphite and brush technique, no other characters appear. A menacing, human man with brown skin, square jaw, white swept hair and a low broken black crown containing a single square gap. Keep identical facial features and head scale between studies. Inked gestural illustration, rough construction marks, broad near-black and smoked violet facets with pale lilac edges, cool gray-blue paper. Restrained amber light only at the forearm. No backgrounds, labels, numbers or extra drawings.
> Show this ONE king in THREE successive full-body action poses from left to right with comfortable gutters. Same face, same scale, same direction almost front-facing angled a little toward viewer left in all three stages. He starts broad and impassive, and as Kest robs power from him the huge dark stone plates break away in stages and expose his wrist. The king is right-handed. In ALL three his OWN RIGHT arm on viewer LEFT is the big angular black-glass armored hand. His own LEFT on viewer RIGHT stays small, unarmored, human and bare. No weapons. A deep wine-purple split tabard and boots stay on his legs throughout.
> LEFT full strength. Both vast abutment-like stone shoulder plates from middle of first reference are intact. He is coiling low to charge, knee bent, pulling a single huge clenched black fist back at viewer left, same dark missing-tooth crown, floor length purple cape. Clear monumental inverted trapezoid.
> CENTER lightning command. Suddenly ruler-straight and vertical. One shoulder plate on bare-hand side is gone. Other side still heavy. His giant black gauntlet rises OUT to viewer left, ONE glass index finger pointing straight UP, other fingers curled into a fist. A small amber Y fissure flares at the knuckles. Bare hand behind his back. Keep the fingertip and crown separate. Stern confidence just beginning to crack.
> RIGHT last attempt. Both massive shoulder blocks have fallen off to reveal a much narrower man, his unarmored left arm, dark sleeveless wrapped tunic and short torn mantle. The same huge obsidian RIGHT hand opens wide in a desperate reaching GRAB to viewer left, aimed slightly towards us, fingers spread and thumb opposed, his palm high enough to be unmissable. The stone cuff has now fallen away, leave an obvious band of exposed warm-brown skin at the wrist BETWEEN the black hand and dark sleeve. He lunges forward with a worried human expression, off balance, reaching too far. Less magic and almost no amber glow.
> Make the read of clenched fist → one raised finger → open palm unmistakable from across the room. Keep full crowns and boots inside the frame. Avoid ghost limbs, debris, decorative filigree, horned helmets, extra people, fireballs, thunderbolts, flying objects, scenery and text.
> ```

### First encounter study · Archived

**Drawing** · [[Archive/Media/Review archive/The same hand - first pass.png|Open sheet]]

**Inputs** · [[Archive/Media/Kest and Veyr/Kest - stolen motion.png|1 · Kest - stolen motion]] · [[Archive/Media/Kest and Veyr/Veyr - the last reach.png|2 · Veyr - the last reach]] · [[Game/Media/The Pit/Rotten Garden.png|3 · Rotten Garden]]

> [!example]- Original prompt
> ```text
> Use case: illustration-story. Create the defining visual for an original dark fantasy isometric game. A landscape 3:2 sheet containing two equally sized cinematic WIDE ink-and-gouache storyboard frames stacked vertically. A thin dark horizontal gutter in the middle. Echo the same two characters, same profile angle and same direction across both frames. Elegant graphic novel draftsmanship. Read the story from their hands alone. No typography or lettering. Original images are character design references.
> Reference 1 defines KEST, the smaller adult thief on the LEFT in both frames. Pitch black shadowed face with only one razor cyan eye-streak, charcoal spiky hair, charcoal drawstring hoodie with rolled up sleeves and short torn deep red scarf. Hero wears no armor and no hood over head. Reference 2 defines VEYR, the taller imposing older human king on the RIGHT in both frames. Swept white hair, low black square broken battlement crown, weathered brown skin, imposing angular clean-shaven jaw. ONLY his own RIGHT hand is giant faceted obsidian glass, fingers like articulate blocks. He extends this right hand horizontally to our left in both frames. Reference 3 is strictly background inspiration for the lower frame's arch silhouette and teal dark space, omit all its characters. Use the expressive ink strokes and angular flat shading of references 1 and 2, deep plum and cool shadows with pale pencil scratches in the light. Graphic value grouping, clean silhouettes, backlit edge, no photorealism.
> UPPER FRAME – on a rainy cold blue rooftop, giant king utterly calm, straight backed with both huge stone shoulder plates from LEFT figure of reference 2 intact. He holds the thief effortlessly aloft in his obsidian right hand by the bunched red cloth at the throat, right arm extended horizontally. The thief grimly looks down at him off balance, spine bent, head slumped, both ivory-wrapped forearms and hooked knives hanging limp. One amber Y fissure in the king's black cuff is the brightest spot. Roof tiles and faint arches in the back. Frame from about the thigh up so we read the acting. Keep the two faces, black hand and contact point distinct.
> LOWER FRAME – same framing in the ruined overgrown jade-colored arches of the Rotten Garden. The king desperately tries the same reach. He has now lost his mantle and BOTH shoulder blocks, just dark plum crossed tunic, white hair, broken crown, wide alarmed human eyes like RIGHT figure of reference 2. A giant black open hand on his extended arm hovers in empty air JUST SHORT of Kest's face. The thief is planted and leans forward, now has two ink-dark forearms. His nearer, small bare right hand has CAUGHT THE EXPOSED HUMAN WRIST of the king from BELOW immediately behind the huge black glove, thumb against the wrist. The king's spread glass fingers project beyond the grip aimed LEFT. A narrow, electric ice-blue Y-shape in Kest's forearm replaces the earlier amber Y. The hero keeps his pale hooked dagger low in his far left hand. Draw faces close enough to recognize both, strong negative space around this contact point, minimum sparks.
> Dominant story: top panel king holds thief, lower panel thief stops king. Make the body language, angles and facial reactions obvious. Two figures only per frame. Never exchange their sides or costumes. No floating knives or hands, no speed blast, no sparkles, no energy ball, no blood, no extra panels, NO words or logos.
> ```

### The same hand · Corrected blade

**Drawing** · [[Archive/Media/Kest and Veyr/The same hand.png|Open sheet]]

**Inputs** · [[Archive/Media/Review archive/The same hand - first pass.png|1 · The same hand - first pass]] · [[Archive/Media/Kest and Veyr/Kest - three guards.png|2 · Kest - three guards]]

> [!example]- Original prompt
> ```text
> Use case: precise-object-edit. Image 1 is the edit target. Image 2 is ONLY the reference for the red-channel blade in the thief's right hand. Preserve the rain, original wide two-panel layout, aspect ratio, framing, value grouping, faces, fingers, all poses, expressions, lighting and silhouettes of image 1 exactly. Change one small continuity error in the BOTTOM panel ONLY.
> In the extreme bottom left corner, the low dagger held by the small thief's nearer fist must be the same red-channel dagger seen hanging in the TOP panel at viewer left. Paint the small blade below his nearer fist in the bottom panel deep charcoal with a vivid vermilion red stripe curving down its center and a thin silver outer edge, red stone at the base, matching the top panel's left-hand-side weapon. Keep its existing position, angle and size. Do not change his other arm catching the king, keep that icy Y fracture blue. No other changes anywhere, do not add another weapon to the grip. Leave the entire upper panel unchanged, including both different daggers. Keep original angular ink-and-gouache sketch art. No text.
> ```

### First Garden study · Archived

**Drawing** · [[Archive/Media/Review archive/Rotten Garden - pale wraps.png|Open sheet]]

**Inputs** · [[Game/Media/The Pit/Rotten Garden.png|1 · Rotten Garden]] · [[Archive/Media/Kest and Veyr/The pair in Blender.png|2 · The pair in Blender]] · [[Archive/Media/Kest and Veyr/Veyr - the last reach.png|3 · Veyr - the last reach]] · [[Archive/player-concepts/scarf/bloodthorn-ashen.png|4 · bloodthorn-ashen]]

> [!example]- Original prompt
> ```text
> Use case: stylized-concept. Design ONE original widescreen 16:9 in-context art study of a boss duel in the ruined overgrown palace of Relentless Revenge. No UI, no lettering. Use image 1 ONLY as the setting, the FLOOR and isometric perspective in the TOP HALF. Disregard the figures, flower monsters and all lower sketches from that sheet. Crop into its quiet slate court so a full-body confrontation fills the center of the image. No split panels or borders. Use image 2 as the authoritative silhouette, materials and scale reference of Kest and Veyr. Image 3 at LEFT is Veyr's crouched fist attack, lean forward, with the angular aqueduct shoulders intact. Image 4 at RIGHT is the BACK view of Kest holding his actual two weapons.
> Single hero and single human king, full bodies and feet visible, camera high overhead looking down at 35 degrees from the horizon like an isometric strategy game, no horizon. The slate floor is a regular diamond grid of broad offset worn cool gray pavers, sparse chipped corners, one broken edge descending into deep black-teal fog beyond the stone. Haunting dark green Roman arches, enormous old olive roots and an empty stone throne at the far upper right behind the king. Two dark red blight flowers sit on opposite OUTER edges of the court far from the figures. Keep the arena floor almost uninterrupted between the two combatants.
> On the LEFT, in the lower left third, the much smaller thief Kest in a springy wide three-quarter BACK view crouch, facing up toward the right. Adult, short charcoal spiky hair, wine-red scarf tip flying behind, hood DOWN, dark gray hoodie with sleeves pushed up, black joggers, dark low sneakers. Both forearms ink black with a restrained single thin ice-blue fracture, bare fingers. He holds two broad, hooked, downward daggers from image 4. In this BACK view his right hand on the RIGHT of his body shows Bloodthorn with the red center and his left hand on the LEFT shows Ashen with the pale blue edge. Leave visible space between the knives and his legs. Kest is about one quarter of the total frame height.
> On the RIGHT at the far end of the diagonal the larger king Veyr leans towards us and to our left, full strength, knees bent, massive stone shoulders like the broken gate at his back, one GIANT obsidian RIGHT fist on viewer left drawn low and clenched with a single blazing Y shaped amber crack in it, his other hand on viewer right fully bare and unarmored. His folded cloak rests behind him. Visible angry middle-aged human face, swept white hair and short broken black crown, dark violet angular armor, boots grounded. His crouching body about 40 percent of frame height, SHOULDERS FAR WIDER than Kest. One breath before his rush. A short amber zigzag opens in the tile at his toe. Strong body language and clear dark contact shadows on the ground, silhouettes separated by several tiles of playable space. A dark plume of distant leaves catches the last light only at the rim.
> Beautiful restrained hand-painted low resolution RPG pixel-art aesthetic, clean clustered colors and angular almost cel-shaded painted light, strikingly close to the quietness and scale of the top arena in image 1. No dark filters over the figures. No huge spell effects, no ornate patterns on the floor, no HUD, arrows, lines, numbers, bars or captions. No duplicate combatants. No additional weapons, bells, candles, collectible symbols, extra enemies, swords, gold, bright windows or sparkles.
> ```

### The first rush · Corrected costume

**Drawing** · [[Archive/Media/Kest and Veyr/The first rush.png|Open sheet]]

**Inputs** · [[Archive/Media/Review archive/Rotten Garden - pale wraps.png|1 · Rotten Garden - pale wraps]]

> [!example]- Original prompt
> ```text
> Use case: precise-object-edit. Make only two very small costume continuity corrections on the SMALL THIEF standing with his back to us at the lower left of this reference artwork. This is the end of his journey, his forearms have turned black with stolen power.
> 1. Change BOTH of the thief's pale striped wrist wraps, only the wrap areas between each rolled-up hoodie sleeve and each bare hand. Replace all pale stripes there with solid ink-black forearms. Paint one very thin, short, angular ice-blue lightning fracture on each black forearm. No bands or white wraps anymore. Keep both of his hands bare, fingers visible, large daggers unchanged. No magical aura.
> 2. The two ivory hoodie drawstring cords just below the scarf are on his back. Remove those two short lines so the BACK of the charcoal hoodie is plain dark cloth.
> Keep absolutely everything else in the image the same, including dimensions, the isometric game perspective, the poses and relative sizes of both figures, his red scarf, red knife on viewer right, silver-blue knife on viewer left, his exposed ankles and dark shoes, the king's clenched black fist with one amber Y, violet mantle, crown, face and hands, roots, flowers, throne, paving, light and negative space. No other changes. No captions or interface.
> ```
