# Working TODO (lead, from 2026-11-29)

The operator asked for this list so that no task is lost. It is a working list, not a status report. A task is
done only with evidence: a commit, test output or bead close. When the list is empty, this file is retired.

## Rebuild every 3D model on the site on real physics (ff-wp-18-r70.6)

The physics is a separate Rust crate on FrankenSim. The site keeps the wasm
and a zip of the source.

- [x] Forest behind the headline: loblolly bark, needles, crowns and taper,
  sway from each pine's own stiffness, cut pines that fall under their weight.
- [x] Log truck: diesel, clutch, ten-speed gearbox, drive axles, springs,
  tires and a load of logs, all drawn from the simulated shafts and joints.
  It drives a road through planted pine, with close views of each part.
- [x] Use the truck in the haul scene, with a loader and skidder on the landing.
- [ ] Log loader chapter: hydraulic cylinders, slew ring and pinion, and a
  grapple that carries logs. The machine already works in the haul scene.
  - [x] Stop the grapple turning over, a log rolling out of the jaws, and the
    long waits over the trailer.
  - [x] Keep spare logs in the pile so the tips find a gap more often.
  - [x] Turn held logs with the boom, so their ends stay clear of the cab.
  - [x] Read wasm memory after each step. A step that made it grow could stop
    the dispatch scene that is live now.
  - [x] Cap the physics in each frame and show the speed really reached.
  - [x] Let a sunk tine, and a log pressed on its neighbor, resist turning.
  - [x] Hang held logs closer to level. In six test loads, 5 swings tipped them
    past 25 degrees, down from 14. Some still slide out.
  - [x] Have the operator lift logs over the standards before their ends arrive,
    and look along the whole log for one that is too low.
  - [x] Ease off the swing for a low log instead of stopping dead, and take a
    badly tilted load back to the pile for a better hold.
  - [x] Try remembering where the jaws came up empty. Some loads got better and
    one no longer filled, so it is out.
  - [x] Fill the truck at every end of the three sliders, and at ten settings
    near the start.
  - [ ] Pass the crate's own tests on the shipped source. Run 2026-12-23 on
    build 49's source: 40 of 43 pass. Run again 2026-12-24 on the same
    loader with the leg and hill test changes below: those two pass, and
    the loading test still fails the same way (0.81). Its first steep grab
    (157.8 s, grab 4, two logs) was a log turned 0.47 in the jaws.
    - [ ] The loading test had a log tilt 0.81 in the jaws mid-swing (the
      limit is 0.4). Find which grab and why, and fix the hold. Traced in
      the wasm: loads tip three ways.
      - [ ] Lopsided: a regrab caught a log 2.1 m off its middle, so the
        grapple tipped on its free pin (0.84). Plan grabs, and check what
        comes up, by where the load will hang; put back what would hang
        steeply. Build 51 had this with the pinched check below, judged
        together (result there). Not shipped.
      - [ ] Pinched: a log held across its widest part by the tips turns in
        the jaws and slides (0.65). Putting back holds with the tips less
        than 0.4 radii under the middle catches it, but also about as many
        carries that stay level. Build 51 had it: on 18 pairs, half the
        dropped logs (58 to 29) but no fewer steep swings (62 to 60), half
        again as many empty grabs and 14% slower. Not shipped.
      - [ ] Scissor: two logs that point opposite ways, the jaws barely
        closed, turn against each other in the jaws (0.72 to 0.99). Not
        understood well enough to fix yet.
      - [ ] In-jaw turning with the jaws well shut (0.66): a pair held
        with their weights 0.3 m either side of the hinge turned 0.6 in
        the jaws and one slid 1 m, while the grapple hung within 0.2 of
        plumb (11-inch, 10-ton job, seed 5, 53-72 s). The squeeze is let
        off to about half once the load is up. Tested keeping it full: no
        help (0.87 against 0.82). The lower log sits in the V at the tips,
        the upper one loose on it in a slot twice its width, with nothing
        above either, and each has its weight just outside the plates. The
        plates' spread fits a real grapple (Tigercat LG4053 is 520 mm
        wide, Cat GLL52 561 mm), so it is the hold, not the drawing.
        Holds with a log's middle beyond the outer plates tipped in 8 of
        10 carries, and others in 4 of about 35. Candidate D refused such
        grabs and put back such lifts. On all 36 pairs against build 49:
        steep swings 186 and 186, two loads no longer filled (11-inch
        28 t), empty grabs 777 against 567, 19% slower, dropped logs 108
        against 132. Fails four of the five bars set beforehand. Not
        shipped. Putting them back 163 times left the count of steep
        swings unchanged, so this is not what tips them.
    - [ ] The grapple's two pins have viscous dampers of 2200 N·m·s/rad, a
      damping ratio near 0.06 with a 12 m log. Real brake links are
      friction brakes of 0.4-2.2 kN·m (Black Bruin's L, S, X and 2S).
      Each steep swing on build 49's worst loads, sorted by what was
      steep: on the 20-inch 28 t load, 6 of 10 were the log turned in
      the jaws and 4 the grapple hanging 0.27-0.35 rad off plumb; on the
      12-inch 25 t load, 15 of 24 in the jaws and 9 the grapple, and 6
      of those 15 also had the grapple 0.70-1.08 rad off plumb; on the
      11-inch 28 t load, 10 of 24 in the jaws and 14 the grapple
      (0.23-1.04 rad). Over the three, 58 of 104 swings were steep: 31
      the log in the jaws, 27 the grapple. So both matter, and these
      dampers let the grapple hang far further than a braked one would.
      - [x] Candidate B: a 1500 N·m friction brake on each pin (the
        middle of the X), the dampers down to 300. Bars, set before it
        was built: on all 36 pairs, no load left unfilled and steep
        swings, empty grabs (+10%), time (+10%) and dropped logs no
        worse than build 49.
        - [ ] Its first load (11-inch 10 t, seed 5) came up empty 28 times
          against 3. Over that load's first 400 s it held 7 of 21 grabs
          where build 49 held all 8, though it steadied over the pile
          sooner (5.6 s against 8.5 on average). Its jaw hinge moved 0.15
          to 0.3 m outward between closing and the end of the lift; build
          49's stayed within 0.1. So the braked grapple seems to close
          hanging inward of plumb.
        - [x] Both pins at each close, first 250 s of that load: boom,
          stick and hanger angles add up to the grapple's tilt in the
          boom's plane. Build 49 closed within 0.045 rad of plumb; B
          closed 0.10 to 0.16 rad off every time (misses 0.14 on average,
          holds 0.11), and on the other pin every miss was 0.04 to 0.08
          where build 49 never went above 0. The brake holds the grapple
          to the stick, so it tilts as the stick does while the boom
          reaches, and under 11 degrees its weight cannot turn it back.
          A brake that let it hang within 3 degrees would be about 400
          N·m, the bottom of the range, and would damp a swing less than
          the dampers on the page now. So brakes trade swinging for
          closing tilted; how the operator swings may matter more.
        - [x] Failed its bars, so stopped after 3 of the 36 pairs: two
          loads (11-inch, 25 t at 24 ft and 28 t at 28 ft, seed 5) had not
          filled the truck at 2400 s, with 65 and 38 empty grabs, and a log
          went 2.42 m into the machine. Over the three, 131 empty grabs
          against 53 and 38 steep swings against 20.
      - [x] Candidate C: each jaw plate bears on a log in two places, its
        arm near the hinge and its floor, where it bore only at the
        single nearest point, so a log in the bowl could pivot on the
        floor with the arm above it never touching. Same bars as B.
        - [x] Failed its bars, so stopped after 21 of the 36 pairs: the
          12-inch 25 t load at 24 ft, seed 6, had not filled the truck at
          2400 s, and steep swings stood at 144 against 99. On the 20-inch
          loads, where the two places merge, it ran the same as build 49
          to the last number; elsewhere steep swings were worse on 10
          loads and better on 4. Empty grabs 274 against 266.
      - [ ] Both candidates made the logs tip more, not less, and both
        left a load unfilled. The page keeps build 49. Before another
        candidate, find what tips the logs in the jaws on build 49 itself
        (the 31 in-jaw swings above), one swing at a time, rather than
        changing the contact model and judging the whole set.
        - [x] Traced on build 49 (`tipwhy.ts`), three loads (11-inch: 10 t
          seed 5, 25 t at 24 ft seed 5, 28 t at 28 ft seed 6). Swings that
          tip turn the machine about twice as hard as level ones (median
          0.31 to 0.58 rad/s2 against 0.14 to 0.27, single logs too), but
          that comes after: in the six in-jaw swings followed through, the
          log starts to tip 0.6 to 2.2 s into the swing, before the machine
          turns faster than 0.1 rad/s, with the jaws moving at about 1
          m/s2. It tips and slides out along its length together (the slide
          is not shown; see the correction below), starting
          0.01 to 0.43 m off its middle, mostly without turning flat in the
          jaws (one turned 1.2 rad), and the jaws open a little as it goes
          (0.46 to 0.63 in one). So limiting the swing would not help. Of
          the 18 in-jaw swings, 6 began with the log already tipped, the
          same log carried again after the swing before, so the counts
          overstate distinct holds.
        - [x] Show what holds a single log in those first seconds: each
          tine's push and whether it sticks, and the squeeze. Needs a
          diagnostic build; a log tilted about 0.15 crept 4.5 cm/s (25 t,
          swing 2), pulled along by about 15% of its weight, which the grip
          should hold still. Done on a diagnostic build of the shipped
          source (`Landing.grips`, `grips.ts`), the same three loads: 12
          single-log carries, none turned past the limit in the jaws, 4
          with the grapple hanging steep. Of the 6 followed through, the 5
          held on the tips (a tine within 6 cm of its tip, below -0.79 on
          the jaw) tilted further as they went (by 0.09 to 0.26, one to
          0.35); the one held higher rose into the bowl and did not. On
          the tips the squeeze stays full, about 100 kN on three or four
          tines against a log of roughly 4 to 6 kN (by its size), and
          most tines sit at 85 to 100% of their friction throughout.
          Correction: this item first said those logs crept 12 to 28 cm
          along their length. That was the log's middle measured from the
          hinge along the log, which moves with tilt alone, as the log
          hangs about a metre below the hinge. Where each tine touches,
          the logs slid 0 to 5 cm in the six seconds. So they tip in the
          jaws without sliding out. The same measure gave the 4.5 cm/s
          above and the "slides out along its length" of the trace above,
          so neither is shown.
        - [x] Candidate E: a tine sunk into bark slides across the log along
          its own groove, but to slide along the log its plate has to push
          through the wood along the grain, which green pine bears many
          times better. Give bitten contacts a separate hold along the
          log's length (three times the push), keeping the grip across it
          as it is. Bars were set first (scratch note-candidateE.txt): a
          quick check on the same three loads, then all 36 pairs. Failed
          the quick check by either measure, so not judged or shipped:
          tine contacts moved 3 to 50 cm along the logs, against 0 to 5.
          It was aimed at a slide the corrected measure shows was not
          there, and it made things worse: opposite tines pulled the log
          along its length in opposite directions, 35 to 75 kN each; in
          six of seven carries the jaws kept closing through the swing (by
          0.05 to 0.25, where before they held within 0.02), and in one
          the log turned flat in the jaws.
        - [x] What lets a log held on the tips tilt in the jaws when the
          tines barely slide along it. Found on a diagnostic build of the
          shipped source that also gives each tine's pull along the log
          (`grips9.ts`, `rock.py`, `twist2.py`, the same three loads; every
          row it shares with the grip build matches to the last digit).
          Eight single-log carries, six held on the tips. The friction
          points mostly along the log (median 63 to 80% of each tine's
          pull, per carry), and the two jaws pull it opposite ways, so the
          tilt does not slide the log round the tips. That pull holds a
          twist: the tines are staggered (one jaw's at 0.2 m either side,
          the other's at 0.07 m), so when one jaw's push is centred further
          along the log than the other's, the squeeze turns the log flat.
          In 166 of the 167 rows big enough to read, the wide jaw's pull
          along the log opposed that offset. The tilt itself is a rock. In
          all six carries the tine on each jaw nearest the log's middle
          ended up pushing 42 to 50 kN. The narrow jaw's other tine let go
          in all five carries where it touched, and the wide jaw's fell to
          0.5 to 10 kN as its contact climbed 1 to 10 cm up the jaw. A tip
          can only push, so nothing holds that end down, and a log rocking
          on a tine does not slide on it. What keeps the log on the tips is
          the V they make. At the jaws' 0.62 to 0.66 its faces lean 24 to
          27 degrees from upright. The tips' grip of 0.807 (a friction
          angle of 39 degrees) locks a log in a V that steep at any opening
          short of 0.875, past shut at 0.86, so the squeeze cannot push it
          up into the bowl. Through each carry the jaws held within 0.02
          and the near tines stayed within 7 cm of their tips, inside the
          10 cm that takes the tips' grip. Plain
          steel's grip (0.45) would let a log rise from about 0.62.
        - [ ] Test that lock: candidate F gives the tips plain steel's
          grip. Bars were set first (scratch note-candidateF.txt). If logs
          caught on the tips then rise into the bowl and stop tilting, the
          lock is what keeps them there. The question then becomes how hard
          a real tip holds once it has bitten in: the code gives a reason
          for 0.807 but no source for the number.
          - [x] Quick check (2026-12-25), the same three loads as the grip
            runs, 600 s each. On the shipped grip (the diagnostic build)
            4 of 12 single-log swings tipped the grapple, and of the 7 level
            ones shown, 6 hung on the tips (lowest tine -0.81 to -0.83) and
            tilted 0.09 to 0.26. With F all 13 were level and tilted 0.00 to
            0.02, none tipped the grapple or turned past 23.6 degrees, and
            only one started on the tips (-0.82); it rose into the bowl
            (-0.51) within 0.7 s as the jaws closed to 0.77. The prediction
            holds: the lock is what kept logs on the tips.
          - [x] The full judge (2026-12-25), 36 pairs against build 49:
            F is within every bar. Steep swings 134 against 186 (bar 186),
            empty grabs 615 against 567 (bar 623), time 32,004 against
            33,162 s (bar 36,478), dropped 128 against 132 (bar 132), none
            unfilled. Fewer steep swings and drops, 8% more empty grabs.
            F still stays off the page: the code's own reason for the tips'
            grip is that a tip sinks into the wood and would have to tear it
            to slip, and F keeps that reason while giving the tip the grip
            of a face that slides.
          - [ ] Find a source for a tip's hold on bark. A search (2026-12-25)
            found none for bark on steel. The abstracts found give sawn pine
            on steel from 0.1 (slash pine, smooth steel, static) to 0.263
            (spruce pine, kinetic) and 0.14 to 0.78 over all conditions, and
            spruce logs with bark holding more than peeled ones only in their
            first week. A tine that has bitten in holds by its bite as well,
            which none of them measures, so neither 0.807 nor 0.45 has a
            source yet. A second search (2026-12-25) found two measurements
            of round wood. On ship decks (Andersson and Sökjer-Petersen,
            Practical Tests with Timber Deck Cargoes, MariTerm for TIMRA,
            2008), logs on a wet painted steel sheet slid at 21 degrees
            (0.38), on plywood at 32 (0.62) and on other logs at 38 (0.78),
            one tilt each, as the report itself warns. Heppelmann, Labelle
            and Wittkopf (Forests 10(7) 568, 2019) pulled spruce logs over
            other logs: with bark 10.52 N/kg static, 7.99 sliding (about
            1.07 and 0.81), peeled 8.31 and 5.60. Neither is a tip that has
            bitten in. A source for the bite still has to come from tests of
            grapples or of a blunt edge pressed into green wood.
            A third search (2026-12-29) looked at how crane simulations set
            the grapple's hold. Andersson (Simulation-Driven Machine Learning
            Control of a Forestry Crane Manipulator, Uppsala IT 20 083, 2020,
            p. 51, read in the PDF) gives the claws on a log a friction of 0.7
            in AGX Dynamics, set for the model with no measurement or source
            behind it; a contact-solver benchmark of a forwarder's grasp is
            said to use 1.0 (not read). Modelling practice is near the
            shipped 0.807, so nothing supports F's 0.45, which stays off. The
            ideas still untried (jaws closed part way on small logs, a whole
            row to spare, the pile on two bearer logs) each need a physics
            build and the full judge.
    - [x] The hill test asked for 16-38 mph on a 5% grade, a guess; the truck
      settles at 38.2 mph making 543 hp, which the road takes at 38.0 mph.
      Check it against the speed the power matches, worked out. Done: it
      asks for that speed, from the truck's weight and drag, within 3%
      (38.2 against 38.0 mph, `mach-test18`, 2026-12-24). Its "106% of full
      fuel" is of `strongest`, a fit the engine test holds within 8%.
    - [x] The leg test rolled a log against a foot that the solid plate now
      stops first, so it never met the leg. Accept the plate as the stop.
      Done, and passed (17, 0 and 11 mm deep, `mach-test18`).
  - [x] Check that no log enters the loader. In one load of 20-inch logs, a log
    lay up to 10 cm inside a stabilizer leg and foot for 17 seconds, so the
    legs are solid now. Measure all 18 loads on the new build.
    - [x] Build 47 still let a log lie through a foot plate for 19 s in that
      load, and another 9 cm into the foot of the steps for a second: neither
      was solid. Plates, toes, gussets and the lower steps are solid now, as
      drawn, with a test (build 48).
    - [x] Measure against the feet and steps as they are drawn. The old box
      for a foot was 10 cm tall and left out the gussets and toes.
    - [x] Raise the drum to the top of the cab roof (4.52 m, drawn 4.515 m).
      A log once lay 11 cm into the cab for a moment on top of a 4.45 m drum
      (build 49).
    - [x] Run all 18 loads on build 49 that way. All 18 filled the truck and no
      log lay inside a part; the deepest a log pressed into steel was 2 cm for
      under a second. 301 grabs held and 218 came up empty.
  - [x] Correct the truck tires to the 478 turns a mile their maker lists, and
    the tread blur on the page with them.
  - [x] Say in the physics source where each size comes from (its README).
  - [x] Check the dispatch scene again with the new build.
  - [x] Take the chapter's still and reserve its height.
  - [x] Retake it from build 49 at the scene's first frame, so the live scene
    fades in over the same picture.
  - [x] Look at it at desktop and phone width and with reduced motion.
  - [x] Merge the chapter onto the speed release: the shared pixel helper, the
    pile settled a hundredth of a second at a time (the same pile), started
    1800 px ahead. Its smoke test passes locally in Chrome and WebKit with the
    previous physics build.
  - [x] Pass the smoke test in Firefox. The chapter took over 20 s to be ready
    there once, with the machine's load average over 600. With build 49 it
    passes in Chrome, WebKit and Firefox locally (load average about 430).
  - [x] Pack the source, run every check, push, deploy and test it live
    (46a1e09a). Live, Chrome and WebKit passed; Firefox timed out on the
    chapter: settling the pile between frames took 29 s where frames are slow.
  - [x] Step the job in a worker, so the pile settles on another core while the
    machines are made, and the physics leaves the page's frames.
  - [x] Build the big scenes one at a time, nearest the middle of the screen
    first.
  - [x] Smoke-test it locally in all three browsers, push, deploy, and pass the
    live smoke test in Firefox (62722b75; Firefox, Chrome and WebKit pass live).
  - [x] Measure it at four times slower CPU, as on a phone. Chrome slows only
    the page, not a worker, so a test copy also slowed the worker fourfold:
    the chapter went live in about 7 s instead of 20 to 23.
  - [x] Bend the hoses without making anything new each frame: they took 14%
    of the page's time at four times slower CPU. Same corners to the bit.
  - [x] Stack and mesh the logs without making anything new in the inner
    loops. Scrolled as a phone at four times slower CPU, they filled two of the
    longest tasks on the page; the stack is now about four times faster and the
    mesh about three, and both come out the same to the bit.
  - [x] Make each machine triangle without making arrays: every shape builder
    comes out the same byte for byte, about 20% faster run cold.
  - [x] Merge machine parts with plain stores. With the triangle change, a
    slowed phone scroll has about ten fewer long tasks and 15% less time in
    them; both merges come out the same byte for byte.
- [x] Mill yard: log deck chain and sprockets, drum debarker and ring gear.
- [x] Trees in the haul scene use the new pines. The lidar scene is real laser
  points and has no tree models.
- [x] Keep an opened bookmark in place in Safari while the charts above it
  settle (`b89df15c`, live).
- [x] Give the young pines beside the road a shape of their own, with every shoot
  at its true size. They were grown trees scaled down and looked like bushes.
- [x] Let the truck's chrome reflect the forest edge. It saw only grass and
  looked olive.
- [x] Give the forest-edge saplings behind the headline stand their own shape,
  and open up the far crowns so they stop reading as solid paper cut-outs
  when the stand is thinned or harvested.
- [x] Settle the dispatch trucks' log loads in half the time, to the same heaps
  to the last bit. One load held the page for 0.2 s while the scene loaded.
- [ ] Make the loader's grabs hold more often (ff-cvmy): no load of the 18 with
  more than 8 empty grabs.
  - [x] Watch empty grabs end-on. In one, the tips came down on the top logs
    instead of between them, and rose 25 cm as the jaws closed.
  - [ ] Report where the operator meant the grapple to go, to tell bad aim from
    a bad plan (diagnostic build, in a copy of the crate).
  - [x] Compare the planner's landing heights with the real ones. Judging by the
    jaw's whole outline closes only 2 to 5 cm of a 10 to 40 cm gap.
  - [x] Measure how far the grapple really leans as it lands. The planner allows
    21.7 cm between the tips; over 52 landings of one load the tips differed by
    1 to 6 cm (tenth to ninetieth percentile). Lowering cannot lean it: the
    boom's end would have to move about 2 m sideways for each radian.
  - [x] Try the planner with the lean the grapple really takes, and with the
    whole outline, on the 18 loads (settings in the diagnostic build). On the
    six loads that did worst, empty grabs fell from 119 to 73 with 3 cm, 74
    with the outline too, 54 with 6 cm and 76 with 9 cm. On all 18, 6 cm left
    242 against 220 shipped: every load at 22 ft got worse (3 to 26, 9 to 43).
    One run of a load swings widely, so the six were partly chosen by chance;
    two more seeds of every load are running with and without 6 cm. With the
    default planner the 18 loads gave 345 empty grabs on seed 6 and 227 on
    seed 7, and 13 to 16 loads had more than 8; one load gave 36 and 9.
    At 6 cm, seeds 6 and 7 gave 601 empty grabs against 572, and one load
    did not fill the truck (20-inch, 25 tons, 24 ft, seed 6). Dropped; noted
    on ff-cvmy.
- [x] Fix the live dispatch scene reading wasm memory before a step that can grow
  it (`crew.ts`, live in `54264d95`). The build before it did not grow there in
  121,075 steps, so no page had hit it.
- [x] Keep the page moving while the 3D scenes build, without changing how
  anything looks (owner's request, 2026-12-22).
  - [x] Audit a desktop scroll: long tasks by figure, slow frames, canvas
    sharpness, flashes (the flash finder misread scroll lag; fixed).
  - [x] Settle the loader's pile and the truck's drive in pieces the page can
    draw between; the pile comes out the same to the bit.
  - [x] Settle the log heaps one stem at a time; build the gearbox and axles in
    parts.
  - [x] Build shader programs one material at a time and read them back before
    the first drawing (one read stalled the page 0.3 s).
  - [x] Let a frame be drawn after about 24 ms of building: `scheduler.yield`
    alone ran three pieces back to back with no frame between.
  - [x] Keep the hero and truck from dropping resolution for good because
    another figure was building.
  - [x] Redraw the lidar scene as soon as it is resized, so it never shows blank.
  - [x] Compare with the live site, built alone and scrolled whole, at desktop
    and phone sizes, the builds taking turns (numbers in the commit).
  - [x] Ship it (`54264d95`) and test it live: Chrome and WebKit passed.
  - [x] Build each program without a pause per material: on `54264d95` Firefox
    brought the truck alive after 23.8 s, against 5.8 s before (`a4e9f570`,
    live; the scenes photographed beside the old build look the same).
  - [x] Pass the smoke test live in all three browsers. Its generic-binary step
    failed in Firefox against the live host whatever was deployed: Playwright
    passed the CDN's zstd on still packed, so the step now asks for an
    encoding it can unpack.
  - [x] Build the truck's engine in parts: with the CPU slowed fourfold, as on
    a phone, it held one frame for about 0.43 s.
  - [ ] What still holds the page (live build, CPU slowed fourfold, whole page
    scrolled at 1400 px/s, 2026-12-23 at load 300, so slower and noisier than
    a fourfold phone): 101 long tasks, 11.8 s in all. The longest are each
    scene starting as it comes into view: the loader 509 ms (77 ms of it
    making the WebGL context), 427 ms near it, 404 ms with 249 ms in the first
    branch call (a branch alone takes about 3 ms, so probably the first call
    compiling), a 375 ms shader compile, and the log pile 327 ms. Measure
    again on a quiet machine, the builds taking turns, before changing any.
    - [x] There is no quiet machine, so measure each task's own CPU time
      from a Chrome trace instead (`cputasks.ts`): the wait for a core is in
      wall time only, which made the list above about nine times too long.
      Unslowed, the whole page scrolled: 19,969 tasks, 6.3 s of CPU, 12 over
      25 ms. During the scroll the longest were scenes being built: a mill
      in the wood basket 42 ms, the lift's clearing 39 ms (straw tile),
      a pile 37 ms, the forests in the drive and the lift 32 ms each
      (needles). A phone takes about four times as long.
    - [x] Again on afd00586 (2026-12-28, unslowed, Chrome on the GPU): no
      task over 50 ms of CPU in the whole scroll, the longest 16 ms at
      1440x900 and 7 ms at 390x844. Twelve tasks passed 50 ms of wall time,
      35 ms of CPU among them: the rest was waiting, mostly on the GPU.
    - [ ] On a phone's first visit (4x CPU, 1.6 Mbit/s) the page blocks for
      700 to 960 ms in the first 10 s, and between 2.5 and 7 s nearly all of
      it is the idle pass laying out skipped sections (`rest` in
      client/home.ts): one section a task, 15 to 103 ms each at 4x, not the
      15 ms its comment says. Each step dirties only its own section (100 to
      400 objects, one layout root), so it is the section's own first layout
      of text and SVG, not the page relaid. Shorter steps would mean laying a
      section out in parts, inside the reader-place code above; not tried.
      First paint 1.55 s, largest paint 1.9 s, no layout shift.
      Re-measured 2026-12-28 at 390x844, the idle pass held off and each
      section laid out alone (style, then layout): unslowed, the 34
      sections take 135 ms in all and 10 ms at most (dispatch 10, race 9,
      the rest 1 to 8). At "4x" the same steps took 1,505 ms, eleven
      times as long, because the slowdown compounds with this host's load
      (240). So the 15 to 103 ms steps above, and most of the 700 to
      960 ms, are this host's: a phone four to six times slower than it
      would take 40 to 60 ms for the two biggest and under 50 for the
      rest. Not changed. Settling it needs a real phone or an idle host.
    - [x] The straw tile, the grass tufts and the needle cells are the same
      seeded shapes in every scene that bakes them: made once and kept now.
      The clearing went from 39 to 14 ms, the forests from 32 to 17 and 16;
      tasks over 25 ms from 12 to 7, startup included.
    - [x] A mill and its yard built in one task: it waits for a frame after
      the mill and after its moving parts now. Scrolling the whole page,
      desktop: tasks over 25 ms from 6 to 2, the longest from 42 to 31 ms
      (the wood basket's first frame, mostly shaders), the time in tasks
      over 12 ms from 589 to 486 ms. Phone size: the mill (46), clearing
      (37) and forest (21) are all under 12 ms now. Screenshots of the
      hero, loader, truck and wood basket match the live site.
    - [x] The wood basket's first frame still built four shaders on the
      spot. three.js names an instanced mesh a "Mesh" too, so a material
      drawn on both kinds was built ahead for one of them only, and its
      `compile` leaves out the shaders it draws the shadow map with. Both
      are built ahead now, the shadow ones by passes over the shadow map
      that draw nothing, a few shapes at a time. The first frame went from
      45 to 14 ms of CPU at phone size and from 38 to 17 ms on desktop; at
      phone size no other basket task passes 23 ms. Screenshots of the
      basket at both sizes match the live site.
    - [x] The page laid itself out twice as it started: once with the
      mono font missing, and again when it arrived (83 and 97 ms of CPU
      at phone size, two runs), with the mono text changing face on
      screen. Only Inter was preloaded; the mono font is now too, and in
      two runs the second layout is gone.
    - [x] The hero built its forest at startup in one task of 107 to 119
      ms of CPU at phone size (the needle atlas and 18 tree shapes), and
      its floor in another of 48 to 54 ms (2,300 bundles of straw). Both
      are built a step at a time now, pausing for input but not for
      frames, as nothing on the page moves yet: waiting for frames put
      the hero's start off by 0.35 s or more. In three runs each the hero
      went live as soon as before (0.82 to 1.05 s, against 0.83 to 1.21
      s) and no step passed 23 ms. The loader and the truck build their
      forests in the same steps, with their usual pauses.
    - [x] Scrolled whole again on `05fad73d`, at 1440 and 390 px, with the
      flash finder lining frames up to the pixel (it found a white box
      planted for two frames): no flashes. Its 8 hits left are trunks
      sliding past in the truck scene (held still, it flags them in 200 of
      237 frames) and one scroll step. After the first layout, no task in
      the phone-size scroll passes 23 ms of CPU.
    - [x] The first layout was 200 to 260 ms of CPU at phone size, spread
      over the whole page. On a plain visit to the top, the browser now
      skips laying out each section until it comes within 2400 px of the
      screen (`content-visibility: auto`), before any figure in it can
      start (1800 px off at most). A link to a place in the page first
      lays out every section up to its target. The rest are laid out one
      at a time while the page is idle: at phone size all within 3 s of
      the hero going live, at 1440 px and in Firefox a few seconds later
      (7 s in Firefox). A reload, a step back or a link from elsewhere to
      a place in the page skips nothing. In three paired phone-size runs
      (load average about 270), the first paint
      came at 0.19 to 0.22 s instead of 0.35 to 0.47 s, the hero went live
      at 0.85 to 1.02 s instead of 1.00 to 1.04 s, and the longest layout
      took 31 to 32 ms instead of 143 to 153 ms. At 1440 px, in two:
      0.25 to 0.28 s against 0.40 to 0.48 s, 0.82 to 0.96 s against 1.00
      to 1.07 s, and 29 to 34 ms against 117 to 160 ms. In a whole-page
      scroll at phone size the longest task fell from 126 to 46 ms of
      CPU; the rest are as before. Checked in Chrome at both sizes, in
      phone WebKit and in Firefox: no section clips anything once laid
      out, every figure is ready after a fast scroll from the top, and a
      reload comes back where it did before. The settled screens I
      compared by eye match, apart from the changes below and the
      repository's new crate sizes. Not tried on a real phone or in
      Safari itself.
    - [x] In WebKit a link to a far place in the page often stopped short:
      to the last section at phone size, 3 times in 6 by 800 to 20,000 px,
      with or without the skipping. Each stop came as a figure
      the scroll was passing started and changed height, and the browser
      moved the scroll to keep the reader's place, which ends a smooth
      scroll. Figures that a link only passes now wait until the scroll
      ends. Then 8 of 8 landed exactly, and the figures near each landing
      place started within 6 s in WebKit and Chrome.
    - [x] Figures moved what follows them as they started, even at the
      widths `heights.json` is measured at. Some charts are drawn on the
      server at one width and scaled to the column, so they were taller
      than the figure once drawn, and every timing line grew 2.4 px when
      its time was written in. `heights.ts` now measures what the server
      drew too. It keeps exact room where that is taller (the rest is
      clipped until the figure starts), at least the room where it is
      shorter, and none where it is already right. Summed over the
      figures in Chrome, the moves fell from 33 to 0 px at 393 px, 131 to
      0 at 780 and 85 to 0 at 1440. Between those widths they fell too:
      295 to 224 at 360, 1280 to 540 at 900, 480 to 81 at 1100. Every
      link in the page now lands on its place at 1440 px in Chrome and
      Firefox; before, the haul and measuring chapters landed 11 to 74 px
      off. No figure moved more than before, by over 3 px, except the
      stem's heading at 412 px (7 to 40 px): its tag widens as it starts.
      (One reading of 72 px for the race at 640 px was 0 measured again.)
      Firefox at 1440 px: 86 to 1 px. The stem's instruction is now one
      line at 390 px, as its saved one is.
    - [x] Half the plan's pages (31 of 62) have Greek letters, which only
      the Greek faces carry. Each page fetched them when its first layout
      met one, and then laid out and shaped the whole page again, with the
      letters changing font on screen: 118 to 126 ms more CPU at phone
      size for the bead table (§42). Each page now preloads the Greek faces
      it has letters for, Inter's for text and the mono one for code. In
      Chrome none of the 31 fetches one late now (30 faces did), no preload
      goes unused, and §42 lays out in 160 to 163 ms of CPU instead of 281
      to 290. The other 31 pages are unchanged.
    - [x] Over a slow phone network (150 ms, 1.6 Mbit/s, empty cache),
      filmed at 390 px, the home page first paints at 1.6 s with an empty
      dark box where the hero's still goes, and the still pops in all at
      once at 2.7 to 3.3 s. A copy of the still under half a kilobyte (40
      and 64 px wide, inline) is now blurred in its place from the first
      paint, and the still fades in over it once it has loaded. Once the
      still is in, the copy goes, so the live stand fades in over the still
      as before; the settled hero is the same to the pixel at 390 and 1440
      px. `stills.ts` makes the copies with the stills. Without scripts the
      still shows as it loads.
    - [x] Looked at the same film for the fonts: Inter arrives at 2.2 to
      2.5 s and the hero's lede wraps one word differently. A fallback
      scaled to Inter cannot fix it. Inter's width against Arial goes from
      105% at 16 px to 97% at 48 px (its optical sizes), so one scaled Arial
      would widen the headings by 8% before the swap. The system font the
      page falls back to is already within 1 to 3.6% at every size and
      weight, and a page cannot scale it. Left as it is.
    - [x] Tried loading the engine as soon as the home page's script runs,
      at low priority, instead of after the hero's scripts. Over a 9 Mbit/s,
      60 ms network, three paired runs each, it started 0.2 to 0.26 s
      sooner but finished only 0.05 to 0.1 s sooner, the link being full of
      three.js meanwhile, and the hero went live no sooner (2.24 to 2.49 s
      against 2.19 to 2.50). Not shipped. The hero waits on the engine's
      first answer and then 0.8 s of building its scene; that wait is what
      is left.
    - [x] Build the hero's scene while the engine works. Timed in a marked
      build: 0.75 to 1.1 s from the hero's script to the engine's first
      answer, then 0.45 to 0.7 s building the scene, one after the other.
      Only the rows each tree copies need the answer; where the trees stand
      needs only the plot's opening trees an acre, which the build reads
      from the same engine's answer to the same choice and puts on the
      section. Now the sky, forest, floor and shader warm-up are built
      while the engine loads, and the trees are posed from its answer.
      Paired against the live build over 9 Mbit/s and 60 ms: live at 1.46
      to 1.92 s against 2.05 to 2.11 (four pairs); with the processor
      slowed four times, 3.36 to 3.41 against 4.19 to 4.29 (three pairs).
      Every still frame, phone and desktop, first and three later years, is
      pixel for pixel the same, and so are the labels. The first version
      failed the WebKit and Firefox smoke: an engine download cut off while
      the scene was still building was reported as an error nothing caught.
      The answer is now marked handled when it is asked for, and a failed
      answer still fails the figure. A new smoke check cuts the engine off
      and fails on that version in Chrome; the fixed one passes it in all
      three browsers.
    - [x] Send the site packed as tightly as brotli packs. The edge packs on
      the fly: the engine went to Chrome at 495 KB as zstd, and brotli at
      its best makes it 387. The build now writes NAME.br beside every
      text file (257 of them, a few seconds), and worker.js sends that copy
      with the file's own type, its own validators and Vary. Live, the
      engine goes out at 387 KB, the largest script at 108 KB (136), the
      basket at 44 KB (53), the county data at 168 KB, whatever the
      browser lists; a gzip-only client still gets gzip, and every body
      decodes to the build's bytes (packcheck: 48 of 49, the one miss
      below). Over 1.6 Mbit/s and 150 ms, paired: the hero live at 6.15 to
      6.54 s against 7.02 to 7.35, the first paint at 1.22 to 1.29 s
      against 1.44 to 1.47 (three pairs).
    - [x] Pages still go out as the edge packs them: it unpacks text/html
      from the Worker, drops its validator, and packs it again (home page
      143 KB as zstd, 134 as brotli, against 100). Not email obfuscation,
      server-side excludes or HTTPS rewrites: all three off for ten
      minutes changed nothing, and they are back on. A page has no
      validator, so it is fetched whole on each visit, as before.
      - [x] One cause was the zone's "replace insecure JavaScript
        libraries" setting, which reads every page for links to a few public
        script hosts. No page links to any of them. Turned off (2026-12-25),
        the edge sends each page to curl as the build packed it: the home
        page at 89,738 bytes against 109,738, with its length and its own
        ETag, and a second visit gets a 304. All 62 pages go out as brotli
        and decode to the build's bytes.
      - [x] The other is the host's visit counter (Web Analytics), which the
        edge writes into every page for a browser's user agent only: Chrome
        gets the home page as zstd, 114,659 bytes, with the counter's script
        tag added. Tried: site.js adding the same counter once the page had
        loaded, and the edge's writing turned off. The edge stopped taking
        the counter's reports at once (404) but kept writing its tag for at
        least 15 minutes, so for about 15 minutes on 2026-12-25 visits went
        uncounted. The edge's writing is back on, its reports are taken
        again, and site.js is as it was. Whether to keep the counter is the
        owner's choice: while the edge writes it in, a browser gets every
        page about 28% larger than the build packs it and with no validator.
        Fixed 2026-12-28 (7fa84aee to afd00586, "Send every page as the
        brotli the build packed" below): the Worker marks its packed copy
        `no-transform` and site.js adds the counter, so pages go out as built.
    - [x] Since the pages go out as the edge packs them, make the home page
      itself smaller. Two maps drawn into it were 46% of it packed: the
      county under the roads figure (39 KB) and the close-up on the wall
      of results (28 KB). Their roads were written as whole positions;
      now each step is written from the point before, the same points to
      the pixel. The page went from 484,502 to 409,783 bytes, 145 to 118
      KB packed. Of four shots of the maps (phone and desktop, no
      scripts), three are pixel for pixel the same and one differs in two
      pixels where a road meets the county line, by 15 in 255.
    - [ ] WebKit's smoke sometimes fails with "Importing a module script
      failed." on the home page: twice in six runs of this build. Leaving
      the home page mid-load in WebKit raises it on the build before as
      well (2 of 66 departures, against 4 of 66 now), so it is WebKit
      reporting a module cut off by leaving, like the "access control
      checks" message the smoke already lets pass. A missing chunk still
      fails the smoke as a 404. Left as it is; the check is not loosened.
    - [x] Offer the hero's still as AVIF, from the same photograph as the
      WebP, which stays for browsers without AVIF. Qualities 55 (phone) and
      62 (desktop) are the lowest at which the AVIF is as close to the
      photograph as the WebP, by SSIM, or closer: 89 KB against 125 and
      240 against 283. Chrome, WebKit and Firefox all take it at 390 and
      1440 px and decode it to the WebP's colours (mean channels within
      0.4 of 255). WebKit decodes it in about twice the time (28 against
      15 ms for the phone still), off the page's thread. On the slow phone
      network the still arrived 0.6 s sooner and the hero went live 0.4 s
      sooner, in three pairs. Both stills were photographed again from
      today's build for this; the light shafts move between loads, so any
      photograph is one moment of the scene.
    - [x] Give the stylesheets, site.js and the hero's stills names that
      hold their content, under /assets/, which the edge lets a browser
      keep for a year. `_headers` matches paths, not queries, so the
      `?v=` addresses were kept for no time at all: on every page after
      the first, the browser asked again for site.css and site.js (and on
      the home page home.css and the still) before it painted. Live
      before, at phone size on the slow network: a second plan page
      painted at 0.63-0.67 s after a 304 for each of its files; a return
      to the home page at 0.62-0.68 s, its still at up to 1.60 s. Live
      after (29a207c8, three rounds): 0.46 s, and 0.51-0.53 s with the
      still at 1.44-1.46 s, every file from the cache (0 bytes). A first
      visit to the home page is unchanged.
    - [x] The truck and the loader showed two machines for most of a
      second as they started: their scenes fade in over a still for 0.8 s,
      and the stills no longer matched the scenes' first frames, at any
      width (a scrolled desktop film caught the truck doubled). The camera
      had moved since they were taken, a phone looks from another side and
      farther back, and under 1000 px the scenes plant a lighter forest.
      `stills.ts` now photographs each scene's own first frame, holding the
      page's animation frames once it goes live: wide at 1440 px, middle at
      999 px and tall at 440 px, where the camera is the same as on any box
      that crops them. The figures pick them at 500 and 999 px, AVIF first
      (16 to 25% smaller than the WebP and as close to the photograph).
      Mean difference between the still and the first live frame, of 255,
      in Chrome: 6.3 to 7.7 at 360 to 440 px (34 to 43 before), 5.2 to 13.2
      at 768 to 999 (17 to 24), 4.9 to 7.2 at 1000 to 1920 (19 to 28).
      WebKit and Firefox at 390, 820 and 1440 px: 1.9 to 10. Between 501
      and 767 px the camera stands up to a third farther back than in the
      middle still (26 to 33 at 520 to 700); a fourth still would close it.
    - [x] Closed without more stills: as a scene goes live, its camera
      stands where its still was taken and holds there through the 0.8 s
      fade, then eases back to its own place at the rate a change of view
      does (`settle` in figures/lib.ts). A box narrower than its still
      shows it filled by height, which is that camera's own picture; a
      wider one (441 to 500 px) shows it filled by width, so the view is
      also shortened to the part shown. Where the cameras already agree
      (up to 440 px, 768 px and wider) nothing moves. Still against first
      live frame in Chrome: 1.3 to 10.4 at 390 to 740 px (19 to 33 before
      from 480 to 700), 7.8 and 1.7 at 1440. Drawn in software, against
      the build before: 9.1 to 10.2 at 520 and 700 px (26.6 to 32.7),
      as at 820 px where nothing changed (9.7 and 10.1). After 300 frames
      both machines stand where they did before, at 480 and 520 px.
    - [x] The stem's heading moved what is under it by 40 px at 412 to
      427 px as the figure started: its tag gains a dot and wrapped. It
      now starts with the room of the one it becomes and keeps that width
      as it changes. In Chrome the header is the same height before and
      after at 360 to 430 px; the first tag is 18 px wider, centred.
    - [x] The hero's still showed the stand in 2024.5, and its scene starts
      in 2020: as the canvas faded in, the trees went back four years and
      the light changed. On a phone the still was also taken in a taller
      box than the one it fills, so it showed the trees a tenth larger.
      Both stills are now the scene's first frame, the phone one in the
      1.02 box every screen under 1000 px gets. On a desktop of another
      shape the camera starts with the lens the still was taken with and
      eases to its own after the 0.9 s fade (`lens` in figures/lib.ts,
      tested by projecting points through the still and the live lens).
      Still against first live frame in Chrome: 3.6 to 5.0 on phones
      (22.9 to 26.0 before), 2.7 to 4.0 at 1000 to 2560 px (14.2 to 16.5);
      WebKit 4.0 to 4.5, Firefox 3.2 to 3.9. Five seconds on, the labels
      stand where they did before to 0.1 px at 390, 1000, 1440 and 2560
      px, and the canvas differs no more than the build before does from
      itself.
    - [x] c040b9d2 swapped the studio's film curve for AgX, with contact
      shadows and a triangular dither. The AgX curve greyed every scene
      (the hero's canopy olive, the loader's paint dull orange; loader
      luminance 142 to 135) and pulled the live scenes off their stills
      (loader 17.5 to 22.2 of 255, truck 7.6 to 10.6, at 1440 px).
      The ACES curve is back; the contact shadows and the dither stay.
      With them alone the stills are as close as before: 18.0 and 8.1 at
      1440 px, 22.6 and 10.3 at 390 (live: 17.5 and 7.6, 22.4 and 10.2).
      Those numbers (`stillpop`) take the scene 2.5 s after it starts,
      with reduced motion, which jumps the loader to a later moment of
      its work; they compare builds, not the fade. Against the first
      frame, the one the 0.8 s fade crosses (`stillfirst`, frames held
      as `stills.ts` holds them): hero 2.2, truck 9.5, loader 8.8 at
      1440 px; 5.5, 10.8 and 8.8 at 390; 4.8, 8.7 and 7.6 at 820. Most
      of that is needles and branches resampled from the 1.5x photograph:
      blurred by 2 px, the truck and loader differ by 4.5 and 4.1.
      Photographed again from this build they differ by 3.7 and 3.4, a
      change seen only at edges with the difference amplified eight times,
      so the stills of 12-25 stay.
      Not measured: the shadows' GPU cost on a phone. Timer queries on
      this machine ranged 4 to 287 ms for the same build, under load.
    - [x] Moving a control moved the page under it in three figures. The
      bare-land value put its words beside a short amount and under a
      long one, so dragging the rate moved everything below the box by
      29 px (a layout shift of 0.086 at 1440 px); the words now always
      take their own line, as they did for most values. The cut-or-hold
      answer gained or lost a line as the price crossed the close band,
      which moved the map under it on a phone, and the wood basket's
      answer moved the board, and the button just pressed, when a mill
      closed. Both answers now keep the height of the longest they can
      give at that width, measured on a hidden copy (`room` in
      figures/lib.ts), with the words in the middle of it. Layout shift
      after input in Chrome: 0 for all three at 1440 px; on a phone,
      0.0016 or less for cut or hold (0.0067), 0.008 for closing Fork
      (0.043) and 0.001 for the best plan (0.013). The audit's corrected
      statement still shortens its figure on a phone, because its chart
      and answer are shorter; the control pressed stays put. The hero's
      185 ms task after a role click was its scene starting: with 8 s to
      start, no click there or in the basket makes a long task.
    - [x] Money and counts in the figures are formatted with one
      Intl.NumberFormat kept for each set of places (`grouped` in
      model/money.ts). toLocaleString builds a formatter on every call:
      11 µs a number in Chrome and 84 with the processor slowed four
      times, against 0.5 and 1.6, for the same strings (tested).
    - [x] One desktop run caught a frame of the loader's boom filling the
      picture after the truck was moved. Moving the truck, changing the
      logs or the next truck starts a new job, and the machine is put back
      at the start at once; a camera that follows the grapple or the upper
      works then glided after it for about a second, through whatever
      stood between. It now goes there with the machine, in one cut. In
      the grapple view, 4, 8 and 12 s into a job, the 2 s after a new job
      had 0.6 to 1 s of frames changing by 10 to 38% of the picture, and
      now have one frame of 29 to 35% and then none.
    - [x] Three more figures moved the page as a slider moved. A sweep of
      every slider at 25 values in Chrome found them. The cruise answer
      took a line more at some fees (127 px against 103), and now keeps
      room like the cut-or-hold answer. The race changed height with each
      new race at every width: its winner's plan, its finalists' plans
      and its answer each took a line more or less (on a phone the
      figure went between 2,470 and 2,610 px). Each now keeps the room of
      the tallest it can show. Choosing candidates by their characters
      missed the tallest plan at 390 and 768 px, so `room` lays out the
      24 widest of a long list, measured on one line in the element's
      font, and measures again once the fonts have come. Laid out in
      Chrome at eight widths from 360 to 1,920 px, none of the 4,096
      plans, in full or short, none of 73,484 cut-or-hold answers on a
      grid finer than the one measured, and none of the 181 cruise
      answers is taller than the room kept. The roads list of legs comes
      in dry months and goes in wet ones; the answer now stands above it,
      and beside the map the side column keeps the height it has had at
      that width (`grown`), so the map no longer resizes with the month.
    - [x] The bids, scale and rotation answers took a line more or less as
      their sliders moved (on a phone 174 px against 127 for bids), and
      now keep room the same way: in Chrome at eight widths, none of the
      3,782 bids answers, the 6,601 scale answers or the 50 rotation
      captions is taller than the room kept. The stem drawing above the
      trunk slider grew by 46 px as the trunk went from 9 to 15 in, and
      moved the slider under the finger. A trunk under 15 in is now drawn
      in the room a 15 in one takes, so the drawing holds within 3 px.
      The race's winner card comes drawn 380 px wide at build time and
      scaled to fit, so on a phone its chart was 156 px tall with small
      labels until the first race drew it at its real width, 214 px. The
      page now carries the card's race beside it, and the card is drawn
      again at its width when the figure starts, 1,800 px before it can
      be seen, and whenever its width changes.
    - [x] Keeping that room cost too much on a phone. Each figure built
      every answer its controls can give when it started (bids ran its
      sale model 3,782 times) and ranked them by width, then laid out 24
      one at a time: in Chrome at phone size with the processor slowed
      four times, 94 to 321 ms a figure, and 40 ms more in Bun for bids
      alone. The build now stores each part's shapes in the page: every
      digit written as a 4, the widest in Inter (JetBrains Mono's are all
      as wide), so 4,096 plans come to 3 shapes and the bids answers to
      33, and a shape is never narrower than a text it stands for. The
      page lays them out together in one layout, as it shows text (with
      `keep`'s no-break spaces, which the copies had left out), and again
      when the fonts come only if they have not: 6 to 16 ms a part, same
      conditions. The room kept is the same as from the full lists at
      every width checked, and laid out in Chrome no real answer is
      taller. The page is 17 KB longer, 1.4 KB gzipped.
    - [x] The hero laid the whole page out every frame. Its labels read the
      canvas's size after the year slider had written its readout, and the
      slider wrote the same words again each frame. The labels now take
      the size `fit` already holds, and the slider writes its readout and
      `aria-valuetext` only when they change. In Chrome at phone size with
      the processor slowed four times, the labels' own time went from 5.1
      to 0.15 ms a frame, and the main thread's work from 24.3, 25.0 and
      24.6 ms a frame to 21.3, 22.9 and 21.8 (three paired runs). A trace
      of every animated figure at 390 and 1440 px finds no layout forced
      each frame now, only one-offs when a canvas resizes or a tag is first
      measured. The dead `tallest` helper is gone from figures/lib.
    - [x] The roads answer changed height with the month, and moved the list
      of roads and the line under it. It now keeps the room of the tallest
      it can give, like the others: 12 shapes with the mill's and month's
      names left out and the widest written in, measured in the answer's
      own bold type (96 shapes with every name took 36 ms to lay out at
      phone size, processor slowed four times; these take 15). Numbers are
      as wide as real ones: every 10th junction in the county, wet and
      dry, gives routes up to 33.2 miles and wet detours up to 2.6. Laid
      out in Chrome, WebKit and Firefox from 360 to 1920 px, none of the
      488 real answers from those junctions, nor any shape with any mill
      and month, is taller than the room kept. Beside the map the list of
      roads keeps its height too, so the line under it stays put.
    - [x] A tap the engine refuses left the tract's mark away from its
      roads. From 22 of 239 junctions sampled, in the far south-west and
      south-east, the route search holds more paths than fforest-landbase
      allows (ResourceLimit, 131,072 retained path indices) and refuses.
      The map moved the mark anyway and kept the old routes, answer and
      table. The mark now goes back to the last tract answered unless the
      reader has moved on. Lifting the limit is engine work, with a rebuild
      of the browser engine: ff-wk6h.
    - [x] The race grid drew all 4,096 plans again every frame for as long
      as it was on screen, so that the winner's ring could pulse: at phone
      size with the processor slowed four times, 23.6 to 25.2 ms a frame,
      32 to 34 frames a second with the main thread always busy. Once the
      cells stop changing (3.35 s into a race, 0.4 s after a slider) it
      keeps a copy of them and each frame draws only the rings over it:
      0.4 to 0.5 ms a frame, 60 frames a second, the main thread busy 23%
      (two paired runs). Read back in Chrome, WebKit and Firefox after the
      first race, a hovered cell, a new race from a slider and a narrower
      window, the grid's pixels are the same as before. A race still draws
      every cell while it plays.
    - [x] Scrolled through at phone size with the processor slowed four
      times, the page's longest task came where the loader is built: the
      graphics context, the loader's stand, its four legs and their rams
      in one go (610 and 467 ms in two runs, the machine heavily loaded).
      The context is now made in a turn of its own, and the stand, each
      leg, the boom's two rams and the grapple each get one, as do the
      truck's frame and its cab: the same work comes in pieces of at most
      188 and 143 ms. The two drive axles share one set of cut gears, each
      differential's alike spiders and side gears too, copied rather than
      cut again: the same 478,392 vertices, a little less work. The loader
      and truck scenes have the same shapes, mesh for mesh; in the haul
      only the far loader's three hoses differ, posed a step further on
      as the simulation runs a frame more before the picture is taken.
      Scrolling is never held: no listener blocks it and every canvas
      lets the page pan.
    - [x] After that, the longest task from the roads to the truck was the
      first drive axle, cutting the shared gears as it went (359 and 384 ms
      in two runs, at phone size with the processor slowed four times),
      and after it one task held the logs, the clearing and the truck's
      bark, each baking textures (269 and 234 ms). Each gear is now cut in
      a turn of its own, each axle is put together in four or five, and
      the logs, the clearing and the bark bake each start a turn: the
      longest task in that stretch is 167 and 195 ms, and the tasks of
      100 ms or more there come to 1,189 and 1,315 ms in all, against
      2,043 and 2,132. The truck figure further down, which builds the
      same axles, had axle tasks of 227 and 232 ms and now has none over
      108. Every scene the truck figure makes has the same shapes as
      before; in the haul, all 92 meshes of the main scene match in one
      run, and in the other only the far loader's three hoses differ; that
      scene came out different between two runs of the old build too.
    - [x] Further down, the haul built each of its three mills in one go
      (137 to 200 ms each in two runs, at phone size with the processor
      slowed four times and the machine heavily loaded), and the
      landing's three decks of logs in another (176 and 195 ms). Each mill
      now lets the page draw two or three times while it is built, and
      each deck is a turn of its own. No mill or deck task comes to 100 ms
      now: the haul's tasks of 100 ms or more went from 7 and 9 (1,163 and
      1,520 ms in all) to 1 and 5 (116 and 885 ms). The longest left there
      are single steps: the tractors' shape, and the first picture after
      the board is sized. The mills' scene has the same 92 meshes as
      before. So do all 100 scenes the loader figure makes, compared on
      the builds before the last change, after it and after this one; the
      last change was mostly there, and its checks had looked at the truck
      and the haul.
    - [x] Each 3D figure made its drawing buffer three times when it was
      first sized: the page sized the canvas, setting the renderer's pixel
      ratio then made a buffer at the renderer's old size, and setting its
      size made the right one again. The loader and the truck, at a ratio
      of 1.75 that gives half pixels, had the page round each size and the
      renderer floor it, so the browser's first look at the canvas made
      two more. The renderer now takes size and ratio in one step, and the
      page leaves a WebGL canvas for it to size: one buffer each, at the
      same size as before, checked at phone size for all five. On a bare
      WebGL canvas the haul's size, at phone size with the processor
      slowed four times, sizing and a draw took 36 ms the old way and
      16.5 ms the new (medians of 15). The scroll-through runs do not tell
      the two builds apart beyond their noise. Screenshots of the five
      figures with reduced motion, at 1440 px and at phone size, are the
      same pixels before and after wherever two runs of one build agree;
      the haul's moving trucks and a corner of the hero differ between two
      runs of either build, and by as much as between the builds.
    - [x] The hero, loader and truck drew fewer pixels whenever their frames
      were slow, whatever held them up. Where the processor is what is slow,
      as at phone size with it slowed four times, fewer pixels only blur the
      picture: in one of two runs main's build took the loader down to 0.35
      of its full width (an eighth of the pixels) and the truck to 0.45, and
      in the other the truck to 0.56. Each step to fewer pixels is now
      tried: when the next stretch is not fast enough, and its frames are
      not a tenth faster on average, the share goes back to where it was and
      stays. On average, since a frame takes a whole number of screen
      refreshes and a step can make some slow frames fast without moving the
      middle one. In two runs each, the loader and the truck now take one
      step and come straight back. Five tests model frames held up by the
      processor or by the pixels; main's version fails the processor's, and
      a version judged on the middle frame fails the refresh one. Under this
      machine's load the hero's frame rate swung from 21 to 60 a second
      within a run at one share, so these runs cannot say what pixels cost
      here, and a real phone, whose graphics may be what is slow, has not
      been tried.
    - [x] Building the truck's wheels, the loader's slewing ring and swing
      drive, and the haul's tractor and mill machinery made the longest
      tasks left between the roads and the truck: 160 to 235 ms each at
      phone size with the processor slowed four times. Each tire, each pair
      of wheel shapes and each axle's wheels now get a turn of their own, as
      do the loader's bearing race, the swing drive's pinion, housing, motor
      and each of its two stages, the haul's tractor (made, taken in and
      merged) and each mill's moving parts. Kit.take reads a part's colours,
      looks and normals straight from the bytes Piece.build makes rather
      than through getX; a test holds it to what getX reads on a whole
      tractor, which main's take passes too and a copy reading the wrong
      byte fails. In three paired runs the longest task from the roads to
      the truck went from 230, 235 and 173 ms to 179, 145 and 101, and the
      tasks of 100 ms or more there from 15, 13 and 6 to 11, 5 and 1. The
      tire, swing drive, bearing and tractor tasks no longer appear, and the
      mill's drum shell takes 99 to 141 ms where it took 159 to 201. The
      truck's engine (110 to 135 ms), its gearbox (about 100) and the
      loader's stand (about 95) are the longest left there. The loader's 100
      scenes and the truck's 67 hash the same as main's, mesh by mesh; the
      haul's main scene matches one of two runs of main, which differ from
      each other in the crew loader's hoses. Screenshots with reduced motion
      at 1440 px and at phone size have the same pixels as main's for the
      loader, the truck and the lidar, and for the hero at phone size; the
      haul and a corner of the hero differ from main's by less than two runs
      of one build differ from each other.
    - [x] The truck's engine (97 to 114 ms) and gearbox (105 to 123 ms) were
      then the longest tasks there, at phone size with the processor slowed
      four times, and the loader's stand took 56 to 75 ms of tasks over 100.
      The crankshaft, the clutch's pressure plate and release, and its discs
      now each get a turn; the gearbox rests after its main shaft and after
      the second loose gear; the stand rests after its deck and after each
      end. In three paired runs the tasks of 100 ms or more from the roads
      to the truck went from 5, 6 and 8 to 4, 3 and 4 (571, 723 and 1,084 ms
      in all to 458, 345 and 465), none of them in the engine, the gearbox
      or the loader's stand. The truck's 67 scenes hash the same as main's;
      so do the loader's 100, in the same order, with three of the tree
      baker's one-quad scenes caught among them because the timing moved.
      Screenshots with reduced motion at 1440 px and at phone size have
      main's pixels for the loader, the truck and the lidar, and for the
      hero at phone size. Next: the tree baker in `nature/stand.ts` builds
      each loblolly in one turn, 100 to 131 ms (about 72 of it in `pine`).
    - [x] `pine` is now a generator, `growPine`, that yields after each ring
      of live branches; `pine` runs it to the end for the forests. The tree
      baker paces it and rests again before the needles' crown. The new pine
      is the same as main's, byte for byte, for 47 seeds at each of the
      three grades, and a test grows two trees turn about and finds each the
      same as one grown at once (it fails if the trees share their branch
      count). In three paired runs under heavy load (213 to 344), main had 4
      or 5 loblolly tasks of 100 ms or more in each run and this has none;
      one broadleaf task (114 ms) is left. Screenshots with reduced motion
      have main's pixels for the loader, the truck, the lidar and the phone
      hero. The haul differs from main's by less than two runs of main
      differ from each other, and the desktop hero only in its live timing
      ("grown in 9.4 ms" against "12 ms").
    - [x] The longest tasks left at phone size with the processor slowed
      four times were then a broadleaf in the tree baker (114 ms), the
      truck's differential case and spiders (91 to 118 ms), the map's first
      task (159 to 572 ms) and the haul's reflections (116 to 208 ms, most
      of it waiting for three shader programs). The broadleaves now grow in
      turns (`grow` yields each round, as `growPine` does), the axles rest
      after the case and after the spiders, and the map makes its county
      outlines in turns. `fit` no longer calls back for the size a canvas
      already has: the map drew its 2,748 counties three times as it opened
      and now draws them once, and the loader and the truck each drew a
      picture (about 85 ms for the truck) that was drawn again at once. The
      map's search list is filled when its field is first used, and
      `reflections` has the driver build what `PMREMGenerator.fromScene`
      draws with while the page goes on. Two faults the repeat pictures had
      hidden are fixed: the hero picked the trees for its labels from where
      its camera stood before the first frame, so two labels overlapped at
      phone size, and the truck's shadow followed its wheels a picture late,
      so a still with motion turned off had the shadow of the other tires.
      Tests: `fit` with a stubbed observer (main's fails both), broadleaves
      grown turn about against ones grown at once, and the three.js
      internals `reflections` relies on (main's three passes it; it guards
      an upgrade). In three paired runs against main, before the reflections
      and the shadow, the long tasks went from 93, 56 and 83 to 82, 54 and
      75, and from 7,053, 4,200 and 6,404 ms in all to 6,470, 3,699 and
      5,587; the map's drawing made 6 tasks of 100 ms or more in each of two
      sets of runs and now none, and the map's first task stayed under 100
      ms where main's took 148 to 177. In three paired runs the haul's
      reflections took 67, 79 and 85 ms where they took 88, 118 and 142:
      building programs had taken 27 to 41 ms of that task (107 in an
      earlier run) and now takes 0 to 9; the rest is the drawing. A run in
      each build had a WebGL context take 429 to 707 ms to make
      (`getContext`), the browser's own work. Screenshots with reduced
      motion at 1440 px and at phone size have main's pixels for the loader,
      the truck, the lidar, the map and the phone hero; the desktop hero
      differs in its live timing; the haul's moving parts (the crew loader,
      the conveyors, the smoke) stand a frame earlier, since it draws one
      picture fewer as it opens; the roads and the race differ from main's
      no more than two runs of main differ from each other. Before those
      two, the loader's 100 scenes and the truck's 67 hashed the same as
      main's, in order; neither touches a shape. The interaction audit found
      no flashes in eleven runs, and the smoke passed in Chrome, WebKit and
      Firefox. Next: the loader's stabilizer and upper works (about 90 to
      120 ms), and the hero's pixel steps, one of which resized its buffers
      in a 226 ms task.
    - [x] The truck's camshafts are now made half a camshaft a turn, the
      gearbox rests after its input shaft, the counter's gears, the output
      shaft and the case, and the axles rest after the side gears and the
      high shaft's differential; the drive shafts and their joints take
      three turns. The loader's cylinders (`ram`), its stabilizers and its
      upper works are made in turns, and it rests between the boom and the
      stick, between the hoist and crowd cylinders, and after the grapple's
      knuckle, its body and the first jaw. Every part is added in the same
      order as before. In three paired runs under heavy load (299 to 445),
      the long tasks went from 98, 141 and 135 to 91, 74 and 122, and from
      7,857, 11,291 and 11,714 ms in all to 7,248, 5,182 and 9,041. Counting
      the tasks of 50 ms or more by the builder that took most of each: the
      gearbox's went from 19 (longest 169 ms) to 1 (53), the stabilizers'
      from 6 (132) to 1 (50), the upper works' from 3 (122) to none, the
      engine's from 14 (131) to 7 (100), the shafts' from 3 to none, the
      loader's own from 14 (146) to 4 (111) and the axles' from 17 (114) to
      9 (89). The loader's 101 scenes and the truck's 67 hash the same as
      main's, in order. Screenshots with reduced motion at 1440 px and at
      phone size have main's pixels for the loader, the truck and the lidar;
      the desktop hero differs in its live timing, and the phone hero by 49
      pixels at one level from a second run of main (main's two runs differ
      by 17,866). The haul, whose crew loader is the same `loader`, differs
      at 1440 px only in its grain: 11,679 pixels by more than three levels,
      spread evenly, with a mean difference of zero. The interaction audit
      of the loader, the truck and the haul at phone size found no flashes
      and no errors, and the smoke passed in Chrome, WebKit and Firefox.
      Left: the truck's own fittings (`outfit`, 93 ms) and trailer body (85
      ms), the haul's ground maps (`plan`, 84 to 133 ms each, most of it
      drawing them when they are read back) and log piles (about 100 ms
      each), and the race grid, which draws all 4,096 cells in each frame of
      a race's first 3.35 seconds (38 to 102 ms a frame in these runs).
    - [x] The haul's ground maps are drawn on an OffscreenCanvas where the
      browser has one: it reads back the same pixels as the canvas element
      did (hashed in Chrome, WebKit and Firefox) without the 60 to 75 ms
      that a canvas element's first drawing cost. The race grid works out
      each cell's colour and place once a race, not in each frame of its
      first 3.35 seconds. The truck's fittings and trailer body are made a
      part at a time (`outfitting`, `trailering`), with rests between the
      frame, the springs, the air bags and the dampers, and the landing's
      and the chip-n-saw's log piles half a pile at a time. Every part is
      added in the same order, and tests check that what is made in turns is
      what was made at once. In three paired runs under heavy load (161 to
      194), tasks of 50 ms or more that drew the race grid went from 35
      (2,281 ms in all, the longest 135) to 16 (1,011, the longest 105), and
      those that worked out its colours from 28 to 3; tasks in the truck's
      builders went from 36 (2,675 ms) to 27 (1,812), with the fittings in 3
      instead of 9, the trailer body in 3 instead of 8 and the frame in none
      instead of 6; and the ground maps in 3 (the longest 87 ms) instead of
      6 (104). The landing's and the chip-n-saw's piles no longer lead a
      long task; the piles left are inside the sawmill's and the pulp mill's
      turns. The truck's 67 scenes hash the same as main's, in order (the
      haul's do not hash the same from one run of main to the next).
      Screenshots with reduced motion at 1440 px and at phone size have
      main's pixels for the loader, the truck and the lidar, and for the
      haul and the map at 1440 px those of main's second run; the rest
      differ from main by less than main's two runs differ. The interaction
      audit of the truck, the haul and the race found no flashes and no
      errors, and the smoke passed in Chrome, WebKit and Firefox. Used once
      the haul's 3D view is built, "Show the best plan" had 0, 0 and 1 long
      tasks (54 ms) against main's 1 (85), 0 and 1 (56), and the view was
      built 1,456 to 1,871 ms after it was scrolled to against main's 1,533
      to 3,312; used earlier, the audit counts the build's own turns. In
      WebKit the live smoke of the cw38 deploy failed in 4 runs of 14 on
      "Importing a module script failed.", with no stack. WebKit raises that
      when a module worker starts just as its page is left and the worker's
      file is cut off, which it reports on the console first as not loaded
      "due to access control checks" (raised as a page error, those words
      were already let pass). The smoke now lets the error pass only within
      a second after that report on the same page; six live runs passed with
      it, two of them through it. Firefox's live run timed out loading a
      page (30 s) under the same load.
    - [x] The haul's skidder is made a part or two a turn and its dragged
      stems two pines a turn, and the crew loader rests between its two
      welds. The sawmill, the chip-n-saw and the pulp mill rest between
      their buildings, cranes and stacks and make the deck's and the pulp
      mill's log piles half a pile a turn; the pulp mill's debarking drum is
      made in the mill's own turns, not in one turn with its moving part;
      and the haul's tractor and trailer are made a part at a time
      (`tractoring`, `trailing`). Every part is added in the same order:
      built in Bun, the tractor, the trailer, the sawmill, the chip-n-saw
      and every moving part of the three mills are byte for byte main's. The
      pulp mill's tallest digester meets the header pipe, so its riser had
      no length and the 18 points of its sides had NaN normals; it is left
      out, and a test checks that no part of a mill, still or moving, nor
      the tractor or trailer, has a NaN in it. In three paired runs under
      heavy load (188 to 264), tasks of 50 ms or more in the haul's builders
      went from 49 (3,591 ms in all) to 28 (2,011): the skidder in 3 instead
      of 8, the sawmill and its deck in none instead of 3, the pulp mill in
      1 instead of 6 and its drum in 1 instead of 3, the chip-n-saw in 1
      instead of 4, the tractor in none instead of 3 and the crew loader in
      1 instead of 3. All tasks of 30 ms or more came to 3,461, 3,394 and
      4,890 ms against main's 4,118, 3,900 and 5,408. Hashed a mesh at a
      time, the haul's shapes are main's but for the pulp mill's, 52 points
      smaller, and three of the crew loader's hoses, which are bent to its
      pose at the moment they are hashed (main's two runs hash the same mesh
      for mesh; only their order varies). Screenshots with reduced motion: a
      second run of cw40 has main's pixels for the haul, the truck, the
      loader and the lidar at 1440 px and at phone size, and the rest differ
      from main by less than runs of the same build differ. The interaction
      audit of the haul at phone size, used once its 3D view is built, found
      no flashes, with 1, 3 and 1 long tasks (the longest 87 ms) against
      main's 0, 1 and 1 (78) under the same load. Chrome's smoke failed
      once, run alongside WebKit's and Firefox's, reading the haul's sum as
      771,642 just after a reset where it expected 776,640; four runs after
      it, two of cw40 and two of main, passed, as did WebKit and Firefox.
      Left: the haul's first picture (147 to 178 ms, most of it building
      programs and handing shapes to the graphics card after the 4-second
      wait for that gives out under this load), the ground maps (`plan`, 34
      to 49 ms), and the sections laid out while the page is idle, 50 to 125
      ms each under this load.
    - [x] three.js moves a shape's points one at a time through accessors
      meant for every kind of attribute; `figures/fast.ts` (loaded by
      `machines/parts.ts`) does BufferAttribute's `applyMatrix4` and
      `applyNormalMatrix` on the array for the plain three-number 32-bit
      attributes nearly every shape has, with Vector3's sums in Vector3's
      order, so every number is the same to the bit, and leaves any other
      attribute to three.js. `fast.test.ts` checks it bit for bit over six
      matrices and points with zeros, minus zero, tiny, huge and NaN; a copy
      that leaves out w differs in 11,629 of 12,000 numbers. In the browser
      the truck's 1,021 meshes and the loader's 1,127 hash as before, and
      reduced-motion screenshots of the truck, the loader, the lidar, the
      map and the haul at 1440 px are cw40's to the pixel. In paired runs at
      phone size (processor slowed four times, load 88 to 106), the long
      tasks while loading and scrolling went from 57 and 50 (3,956 and 3,478
      ms) to 37 and 20 (2,492 and 1,321 ms), and point moves were in 2 tasks
      of 50 ms or more instead of 29 (105 ms against 1,713). With reduced
      motion the haul's redraws (a hover, a new plan, the camera) no longer
      move its time on: each had moved the trees, the smoke and the crew on
      by the time since the last, so 24 hovers over the truck chips changed
      855,814 of the canvas's 1,007,842 pixels by up to 203; now by at most
      6, mostly 1 or 2 levels and zero on average, as a frame's dither
      changes. That was also why three crew-loader hoses hashed differently
      from load to load; two loads now hash the same, all 1,127 meshes. The
      hero, the other figure redrawn on demand under reduced motion, was
      already still (the same year reached with 2 key presses and with 10
      gives the same pixels). Scroll audit of cw41a at 1440 px and at phone
      size: layout shift 0.0005 and 0, no console errors, and no flashes but
      the truck's passing trees and the cards' fade-in; at phone size no
      long task while scrolling. Smoke passed in Chrome, WebKit and Firefox.
      Left: the figures' mounts, most of each their first layout (taking it
      a frame later would show a figure half drawn when it mounts in view);
      the trees' rows solved in the physics wasm, a row a task (finer turns
      need the crate rebuilt); and the page held at 1,100 px a section until
      each is laid out, which under heavy load leaves it 13% long at 1440 px
      while it is read.
    - [x] The loader's clearing and the truck's road each baked the straw
      and the grass, laid the land and placed the tufts in one go.
      `clearing()` is now async and `Road.make()` replaces the constructor;
      each bake, the land and the grass take a turn of `breathe`'s, and
      nothing goes into the scene until all of it is made. The truck and the
      loader hash as before, all 1,021 and 1,127 meshes, and their
      reduced-motion screenshots, like the haul's and the lidar's, are
      main's to the pixel at 1440 px and at phone size. In paired runs at
      phone size (processor slowed four times, load about 350), tasks of 50
      ms or more holding the clearing or the road went from 5 (97 to 128 ms,
      570 ms in all) to none, and none of their turns reached 30 ms. 98
      tests pass; smoke passed in Chrome, WebKit and Firefox.
    - [x] Opening a canvas's WebGL context and setting three.js up on it
      each took over 20 ms at phone size with the processor slowed four
      times, and each 3D figure did both in one task: `rendererFor()` now
      waits a turn between them (the hero with `soon`, since it starts
      before anything moves), and the lidar draws its first picture a turn
      after three.js starts. The loader's swing-drive stages build their
      ring, sun and carrier a turn each, and its slewing ring's teeth get a
      turn of their own. The truck, the loader and the haul hash as before,
      all 1,021, 1,127 and 1,127 meshes; reduced-motion screenshots of the
      truck, the loader and the lidar are cw42's to the pixel, and the
      haul's 1440 px one is the other of the two pictures its redraws
      already alternate between (main's after a hover, to the pixel). In
      paired runs at phone size (load 450 to 890), tasks of 50 ms or more
      setting three.js up went from 8 (857 ms) to none and those holding a
      swing-drive stage from 3 to none. Frame gaps while scrolling, four
      pairs in ABBA order at load 440 to 980, could not tell the two apart:
      6,467 against 6,636 frames, 840 against 800 gaps over 50 ms, and about
      23.5 s lost to slow frames each (leaving out one 6.8 s stall of the
      whole machine). 98 tests pass; smoke passed in Chrome, WebKit and
      Firefox.
    - [x] The haul's aerial forest baked its needle cells in one task (up to
      59 ms at phone size with the processor slowed four times) and
      photographed each kind of tree, sun's picture and every row of views,
      in another (up to 116 ms); the bark bake for the truck and for the
      hero's, the lift's and the drive's forests drew its two passes in one
      (over 50 ms). The needles now bake a column a step under `pace`, the
      stand takes a turn after the sun's picture and after each row of
      views, and the bark a turn for each pass (`bakingBark`). The truck,
      the loader and the haul hash as before; reduced-motion screenshots of
      the truck, the loader and the lidar are cw43's to the pixel, the
      haul's main's (at 1440 px the other of its two still pictures), and
      the hero's differ only in its timing readout. In paired runs at phone
      size (load 280 to 350), tasks of 50 ms or more holding the needle bake
      went from 2 (143 ms) to 1 (108 ms), and the stand's own time in them
      from 53 ms to none. Frame gaps while scrolling, eight pairs in ABBA
      order at load 215 to 420, could not tell the builds apart (worse in
      three pairs, better or the same in five). 98 tests pass; smoke passed
      in Chrome, WebKit and Firefox.
    - [x] One phone-size run had a 54 ms task where the lift's trees solve
      their sway rigs (`grow`). What it costs depends on how far the hero's
      years have run when the lift is built, and the lift and the drive
      solve the same rows again, each in its own stand. Share solved rows
      between stands of the same crown (a physics build).
      - [x] Written with a test that a second stand of the same crown
        solves no rows and sways the same to the bit. Run first on the
        period change (below): both rows tests passed and the period test
        failed, so the rows went onto build 49's own tree code and every
        tree test ran again (`ff_machines_rows`): 11 of 11. The first chain
        went on to the browser build after the failure, because the farm
        runner exited 0 whatever cargo did; it passes cargo's code on now.
      - [x] That only spares the drive: the lift is the first stand of its
        crown. So the crate also solves the rows a set of sizes needs, a
        few at a time (`Trees.rows`, as `branches` does), with a test that
        it solves at most that many a call and leaves none for sizing. The
        page solves one a frame before the lift and the drive size their
        pines, and the hero solves every size its trees take over the
        years once its wind has loaded, rather than one row each time a
        tree grows past it while the years play. Shipped with the build.
        One load and both kept truckloads came out the same as build 49 to
        the last digit. In one phone-size run no `grow` task passed 12 ms,
        and the rows came one a call, the longest 13 ms (22 ms on desktop,
        in one run each with the machine at load 300). The 54 ms task had
        shown in one of three earlier phone runs.
      - [ ] A row is still one task: 13 to 22 ms here, so likely 50 to 90
        ms on a phone, where all of them were one task before. Solve a row
        in parts (its bisection, then its five rigs) if a phone shows it.
- [x] Build the trees' sway rigs in parts: one Rust call holds the page about
  0.12 s here, and 0.6 s with the CPU slowed fourfold. By the source it is the
  64 branch springs, each a beam FrankenSim solves when the trees are made (not
  timed alone); a few at a time between frames would give the same numbers.
  Needs a physics build.
  - [x] Let the crate solve them a few at a time (`Trees.bare`, `branches`),
    with a test that the branches come out the same to the bit.
  - [x] Build it on the farm (build 47) and have the page solve four a frame
    (in the loader release tree).
  - [x] Pass the crate tests with it. The branches test passed on build 49's
    source (2026-12-23, `mach-test17`) and in the rows run. Since then no
    profile (all unslowed, as the 0.12 s was) has a task near it; the
    longest is `grow` (54 ms), above.
  - [x] Drop the branch length the crate no longer reads (build 48).
- [ ] Read each tree's sway off the grid of solved trees by its period, not
  its frequency. A pine sways about as 1/(height x slenderness), so a straight
  line through the frequency overshoots between grid rows: by an estimate about
  8% too fast at 6.5 m (rows at 3 and 7 m) and 1.4% at 17 m. The period then
  goes as height x slenderness, which a grid reads exactly. Add a test of grid
  trees against the same trees solved alone, to measure the real error first.
  Then change it. After tests 17 has run on the shipped source.
  - [x] Measured on the farm (2026-12-24): 38 trees between the grid's rows
    and shapes, against the same trees solved alone. Reading rates is up to
    10.6% too fast (5 m, the stoutest), reading periods up to 8.9% too slow
    (5 m, the thinnest). Periods are within 1.8% up to 85 thin, 1 to 3.6%
    at 100 and 4 to 9% at 115, where rates are within 2.3%. The bar set
    beforehand (under 2%, and better than rates) failed, so the page keeps
    reading rates. Neither reading holds at the thin edge of the grid; that
    needs a closer column there, not another way of reading it.
- [x] Retake the still pictures and share images. The hero's first frame and
  the truck's still have the new pines (`426889c9`), and now so does the home
  card. The haul view on the questions card came out the same (0.06% of its
  pixels changed), so it stays.
- [x] Say on the bead what is modelled and what is simplified (ff-wp-18-r70.6).
- [x] Start a 3D figure again when the browser gives its WebGL context back. A
  phone may take a tab's contexts away while it sits in the background and
  give them back empty. The canvas then showed white, and once the context
  came back three.js set itself up again without the baked textures: black or
  washed out in Chrome; bare trunks, black logs and no grass in WebKit.
  `client/home.ts` now hides a canvas while its context is gone, so the still
  or the map under it shows, and when the context comes back puts a fresh copy
  of what the server drew in the figure's place, to start as it comes near the
  screen; the old scene's loops let go (`loop`). Lost and given back by hand
  (`WEBGL_lose_context`) at 1440 px, the hero, the loader, the truck, the haul
  and the lidar each came back live in Chrome, and the hero, the truck and the
  haul in WebKit, with no errors. The smoke now does the same to the hero,
  checks that its canvas stands aside, and runs the stand's controls again
  after; it passed in Chrome, WebKit and Firefox.
- [x] Keep a 3D figure's size when the window reports one pixel. In a sweep
  of the live page at 1440x900, Chrome once reported the window 1x1 for a
  moment; the hero floored that to a canvas of 0x0, 256 WebGL errors
  followed (drawing into a framebuffer of no pixels), and the hero took the
  odd shape for a new one and dropped the still's lens. `fit` now keeps the
  size a canvas had below 2 CSS px. With the window squeezed to 1x1 for a
  second on purpose, the live page gives those 256 errors and the build none,
  its canvas staying 1440x900. A test in fit.test.ts fails on the old floor.
- [x] Stop the shadow warmup's warning ("Textures of render targets cannot
  be cloned"), on every page that draws the stand. `compileShadows` copied
  each shadow material to build its program, and three.js leaves a baked
  picture out of a copy, with that warning; the copy now shares the
  shader's uniforms (`copy` in nature/light.ts). Programs do not depend on
  them: the truck's reduced-motion picture is the same to the pixel, the
  hero's but for 53 pixels of its timing readout. A test fails on a plain
  copy. The sweep found nothing else on either size: no page errors, failed
  requests or sideways scrolling.
  - [ ] The live smoke of that build (3ecd4c37) failed once in Firefox,
    "Field chart labels must fit with at least 2px between them at 320px",
    and passed on a rerun; it is the first such failure in 30 Firefox runs
    (host load about 200). Not reproduced: the same check in Firefox at 320
    px fit in 6 of 6 runs, at the moment the figure had grown and 3 s later,
    and in 2 of 2 with the web fonts blocked. The labels sit at fixed places
    from the chart's width. If it comes back, keep what the check saw.
    The check stays as strict as it is.
- [x] Bring blocks in whole on a flick. Every block on the home page
  (headings, openers, tiles, figures) rose 26 px and faded in over 0.9 s once
  an observer saw it 6% above the bottom of the screen. A flick crosses more
  than a phone's screen in that time, and the observer runs on the main
  thread, late while scenes are built. Recording every compositor frame
  while the whole page scrolled at 1,400 px/s at phone size, twice (a
  screencast placed by its own scroll offsets), the first scroll showed up
  to half the screen's rows blank at 55 to 84 places the second showed
  full. With scripts off there were none; with the section skipping off,
  80; with the recording's own frame log off, 84: it was the entrances.
  While the page scrolls faster than 900 px/s, every block within a screen
  of the view is now put in place at once (client/home.ts, `swift` in
  home.css). At 300 and 600 px/s none is, and blocks rise as before. The
  same recording of the build left 1 such place, against 55 for the build
  before on the same server. A new smoke check in Chrome flicks 5,300 px at
  2,000 px/s and looks at every frame for a block over the top four fifths
  of the screen not wholly shown: 135 sightings on the build before, none on
  this one. It passed in all three browsers' smoke (the check runs in
  Chrome only: it needs the compositor's own scroll gesture).
  - [x] Live (ec744a3f, smoke passed in all three browsers): the whole page
    at phone size, no such place and no flat or flickering canvas in 5,621
    frames (host at load 235), against 82 and 84 this morning on the build
    before. At 1440x900, 2 places, and no canvas.
  - [ ] What is left is Chrome not yet having painted, not the entrances:
    for a moment at 27,800 px the loader's card was cut straight across
    mid-slider, the screen below blank, as the loader scene was built (one
    local recording, load 230); and in the first half second of a scroll
    begun 1.5 s after load, below the first screen, while the hero and its
    engine start (live, at both sizes in some runs, load 235 to 400; the
    hero had grown 1,680 of its 481,474 tree-years). Settle both on a real
    phone or an idle host before changing anything.
    - [ ] Main-thread waits on the graphics process, at desktop size.
      Scrolling the home page to the bottom at 1440x900 in screen-sized
      steps every 220 ms, Chrome ran 0 to 17 tasks over 100 ms a run (the
      longest 1.25 s; host at load 130 to 350): shader programs linking as
      a figure first draws (three.js reading the link back), a figure's
      new WebGL context starting (its first extension lookup), and copying
      a finished bake (`copyTextureToTexture`, in `shed`). The longest at
      phone size was 159 ms. Each waits on the graphics process, which
      other sessions share here; measure on an idle host before moving
      any of it. Again 2027-01-01, live, host at load 78 and 89: one task
      over 100 ms in the first run (267 ms at load, in Chrome itself),
      eight in the second (link readbacks and a 314 ms `shed` copy, at the
      truck and loader). Ruled out: warming the Studio's programs for the
      canvas while it draws into `main`. The output colour space is in a
      program's key only for non-raw materials, and every material the
      Studio scenes draw is a `RawShaderMaterial`.
- [x] Fade the race grid's picture as its first race starts. The finished
  race drawn at build time sat under the canvas and went at once when the
  page's own race came in, which starts from an empty grid: the grid was
  black for a frame (the recording above found it as the one flat canvas on
  the page). It now fades over 0.45 s as the first plans come in, and at
  once with reduced motion. The grid's largest drop in brightness between
  two frames went from 13 to 4 (of 255).
- [x] Bring the header's background on with the scroll itself. The header
  is clear over the hero and draws its dark glass once site.js sets
  `scrolled`, from a scroll listener, at 24 px; on a page busy starting its
  scenes the class came frames late, and the hero's labels slid under a
  clear header meanwhile. Recording every compositor frame of a flick from
  the top in Chrome, the page showed through the header in 18 of 21 frames
  past 40 px at phone size and 13 of 26 at 1440x900 (live, the build
  before). Where the browser has scroll timelines (Chrome, Safari and
  Firefox all do now), a layer under the header fades in over the scroll's
  first 24 px, with the scroll and not after it (`solid-top` in site.css);
  elsewhere the class still draws it, and it still sets the progress line.
  The same recording of the build: none of 44 and none of 34 frames. At
  rest the header is the same as live in all three browsers at both sizes,
  at the top and scrolled, with the phone menu open, and on the plan (a
  solid page), but for antialiasing at the edge of the search icon. With
  reduced motion the layer follows the scroll the same way.
  - [x] Live (8eb40f8c, smoke passed in all three browsers): none of 7
    frames at phone size and none of 9 at 1440x900 (fewer frames caught,
    the host at load 350). Built from an export outside the SSD, which
    renamed every script once: the bundler's chunks depend on the folder.
- [x] Look for layout shift on every kind of page: the home page, the plan,
  two reader pages, the questions, search and the 404, each loaded and then
  scrolled to the bottom and back, live, in Chrome at phone size and at
  1440x900. None, but one of 0.0005 on the home page at desktop size, 1 s
  after load (an `i.joint` and a `span.meter` moved).
- [x] Give the loader's and the truck's stills names by content. Their
  markup (figures/lib `rigStill`) named media/ as it is, served with
  `max-age=0, must-revalidate`, so a returning visitor's browser asked about
  each again (a 304) before it showed the picture over an empty scene box.
  The build now points all 12 at their copies under /assets/media/ (a year,
  immutable), and check.ts refuses any `img`/`source` under /media/; run on
  the build before the change, it did. Live (eb4200e7, smoke passed in all
  three browsers): no page links a picture under /media/, the 12 copies are
  served immutable, the old addresses still answer. Scripts kept their names.
- [x] Let go of what a bake no longer needs. Adding up each WebGL context's
  textures, renderbuffers and buffers at an iPhone's 390x844 at 3x, the five
  scenes held about 750 MB once all were built. The straw, grass and needle
  bakes each kept their multisampled target for its two textures, with its
  four-sample colour and depth buffers (52 MB for the straw tile alone),
  though nothing draws into them again; and each scene's sun shadow kept a
  2048 px colour texture of four bytes a pixel beside the depth it reads.
  `shed()` (nature/needles.ts) copies a bake's textures into a plain target
  and disposes the multisampled one, and the shadow's colour is one byte a
  pixel: about 480 MB in all now (the hero 175 to 85 MB, the loader 212 to
  122, the truck 204 to 114). Reduced-motion screenshots of all five scenes
  are the same to the pixel at both sizes in Chrome and in WebKit, but for the
  hero's timing readout; no WebGL warnings. A test checks that the copy keeps
  the bake's size, format, filtering, wrapping, anisotropy and mipmaps
  (dropping the wrap fails it).
- [x] Keep the scripts a page opened before a deploy still needs. A deploy
  serves only the files of the new build, and nearly every script's hashed
  name changes with each build, so a page opened before one found the scripts
  of the figures it had not yet shown gone (404) and said "This didn't load".
  `bun run carry` (web/src/carry.ts, now in `bun run deploy` before the
  upload) reads the live site's pages, follows the files they load, and copies
  into out/ each hashed file the new build lacks, with its packed copy when
  that is the same file. Tried against the live site with another build as the
  new one: it carried all 43 such files (each with its .br), byte for byte;
  the old home page then started all 21 figures, with no failed request and no
  console error, where without it none started. A page two deploys old is not
  covered.
- [x] Measured, no change: the far sections' first layout. At phone size with
  the processor slowed fourfold, the 33 sections the page lays out while idle
  cost 20 to 100 ms each, 1.6 s in all: building the layout tree, shaping
  their text (`text-wrap: pretty` and `balance`, which set the line breaks)
  and laying them out; selector matching is about a tenth. A section is a
  heading and one figure, so there is no smaller part to lay out at a time.
  Also measured: scrolling the whole page in Chrome, no flashes in the
  screencast (1,214 frames at 1440 px, 3,005 at phone size) and layout shifts
  totalling 0.0005 and 0.0002, both the hero's meter settling at load; the
  hero's main thread busy 3.7 ms a frame unslowed (32 ms slowed fourfold, most
  of it the Rust physics).
- [x] Bring the new biophysical scene (chapter one, `b7530eac`) up to the
  others before it goes live. Its stand cast no shadow at all: the casters'
  shaders wrote nothing to the sun target's colour buffer, so ANGLE refused
  every draw ("active draw buffers with missing fragment shader outputs") and
  each tree and the ground were lit as in the open, washed pale. They write it
  now, as forest.ts's do, and the smoke fails on any `GL_INVALID_` console
  message (with only that bug put back, it fails). The camera stops down to
  0.55 and the mist is 0.55 as thick, for an open stand seen from outside;
  the ground is the hero's straw tile in each stand's duff colours and runs
  240 m into the haze where it ended in an edge against the sky, shaped on
  the graphics card (else 17,700 heights on the main thread at each change of
  region); a fire year shows ash, not snow over it; embers, rain and snow give
  light the picture can hold (they came out white) and follow the slope. It
  builds its programs in the background as the other scenes do: in four
  paired runs at phone size slowed fourfold its longest task went from a
  median 209 to 150 ms, though its long tasks add up to more (708 against
  570 ms) and it is live later (1.5 s against 0.8). On phones the stage no
  longer runs 28 px past the column (through the aspect ratio its least
  height set its width; tablet columns under 626 px did the same), the six
  regions swipe in one row, and the region's story sits under the stand, not
  over a third of it. The kicker and note say plainly what it shows: worked
  examples at representative sites, and the federal surveys `fforest-ingest`
  compiles for a reader's own land. Its context holds 49 MB at 390x844 at 3x
  (all six, 546 MB); no WebGL warnings. Smoke passed in Chrome, WebKit and
  Firefox; a context lost and given back by hand restored it in both Chrome
  and WebKit. Deployed (`8ec0eab8`) with the first real carry: 44 files of
  the version before; that version's page, opened on the live site after,
  started all 21 figures with no failed request.
- [x] Let the biophysical scene draw fewer pixels on a machine that cannot
  keep up, as the other scenes do (`pixels`). It drew every device pixel
  always, 1.8 times the others' at 1440 px on a 2x screen. Here it keeps 60
  frames a second even slowed sixfold, so it holds full size; with frames
  held to 33 ms it stepped from 2680 to 2144 px wide, found that no help, and
  went back, as the hero does (the build before held 2680 throughout). On
  phones its labels are smaller, so they cover about a quarter of the stand
  where they covered two fifths. Also measured, no change: the whole page
  scrolled in Chrome, no flashes at phone size (1,976 frames); at 1440 px the
  two the screencast flagged were a heading fading in and the truck driving.
- [x] Keep the reader's place when the page's width changes: a phone turned,
  a window resized, a tablet's split view. Browsers keep the scroll offset in
  pixels while everything above reflows (the page 56,500 px tall at 390 px,
  48,700 at 844), so Chrome, WebKit and Firefox all left the reader two to
  nine screens from the figure they had been looking at, landscape and back.
  `client/home.ts` notes the block in the middle of the screen as the reader
  scrolls and, when the width changes, scrolls the same point of it back to
  the middle; it holds the place while the charts redraw for the new width
  (0.6 s at least, until the page is still for 3 frames, 2 s at most), and
  lets go at once for the reader's touch, click, wheel or key, or for a jump
  bigger than the page's own change (a script, the find bar). After: every
  figure probed stays on screen in all three browsers, a narrowed desktop
  window keeps it, a wheel scroll during the hold stands (a planted build
  without the let-go undid it), and a script's scroll right after a turn
  lands (an earlier version undid it in WebKit, which sends the resize event
  a frame late; the smoke caught it). Also measured, no change: no figure
  links a shader after it goes live; a region switch in the biophysical
  scene costs at most 10 ms of CPU; no flashes while the phone turns.
- [x] Keep the race figure's note on a plan inside its grid. Its left edge
  sat where the cell is across, up to 58%, and it is up to 248 px wide, so on
  a phone it ran up to 143 px past the grid and 108 px off a 320 px screen,
  cut through the sum it gives (the same in Chrome, WebKit and Firefox; 48 px
  past the grid at 1440 px). Now its left edge is the cell's share of the
  grid less that share of its own width, and it is never wider than the
  grid: 0 px past it at 320, 390 and 1440 px in all three. Also measured, no
  change: the whole page scrolled in WebKit at phone size, 2,336 frames of
  video, no flashes (the one flagged was this note, raised by the test's
  mouse left over the page).
- [x] Time the home page's largest paint from when its still starts to show.
  Chrome takes an image that fades in from transparent as painted only when
  its fade ends, so the still's 0.9 s fade counted as waiting: on a phone as
  Lighthouse models one (CPU slowed 4x, 1.6 Mbps, 150 ms), largest paint
  3.1 to 3.3 s live, 2.5 to 2.7 with a 0.3 s fade, 2.15 with none. Starting
  the still at 1% instead of 0 changes no pixel (the old and new heroes
  match with the still missing, half loaded and loaded, in Chrome and WebKit)
  and brings it to 2.0 to 2.3 s, inside the 2.5 s Google calls good. Also
  measured, no change: every slider dragged end to end with the CPU slowed
  4x answers within 125 ms (the map's redraw is the heaviest, about 15 ms
  at full speed; drawing it in batches was slower and not the same picture).
- [x] Show the biophysical figure's controls again. An edit in `61e01334`
  that added the story line's rule before each `.bio-bar` selector also took
  the no-script rule's selector, leaving `#fig-biophysical .bio-bar
  { display: none }` for everyone: no play button, year slider, views or
  light vectors at any width. Restored as the figure's author has it in the
  working tree, with the light-vectors button on a row of its own below
  960 px (it had widened the play button's column from 50 to 119 px).
- [x] Keep a passage reached from a search result on screen. A link with a
  text fragment (`#:~:text=`, as Google's results give) opens the home page
  with the far sections still skipped, and as the ones above the passage
  were laid out a second later it left the screen: on a phone in Chrome 24
  of 29 passages moved more than 100 px, most by 1,800 px (the race section
  is 1,184 px skipped and 2,950 laid out), and in Firefox all 8 tried.
  Chrome's scroll anchoring lets go while a block on screen is still
  sliding in. `bring` now puts the block in the middle of the screen back
  where it was when it lays out a section wholly above the screen; all
  three browsers anchor at once or not at all, so this never doubles up.
  After, Chrome: 0 of 29 moved on a phone, 0 of 29 on a desktop (1 was a
  phrase that occurs twice); Firefox 4 of 8 kept (the rest it lands wrong
  before any of the page's code runs); WebKit kept them before and after.
- [x] And on the live site, where the network and a slower page change
  the timing, a passage still fell 746 px off the screen just after
  landing: 2 of 3 tries of one passage. Chrome lays out the skipped
  sections within a screen or so of the view itself, the frame after a
  jump; the page's approach observer is a task that can come after that
  frame, and a section straddling the top of the screen is Chrome's own
  anchor while skipped, so its growth went uncorrected. Now a scroll of a
  screen or more brings the sections near the view in the scroll's own
  event, and `bring` corrects for any section that starts above the
  screen, not only one wholly above it. One passage, Chrome at phone
  size, the three builds in turn: the place lost in 3 of 29 runs before,
  5 of 30 with the `bring` change alone, 0 of 30 with both (20 at full
  speed, 10 at a fourfold slower CPU). Firefox and WebKit land as they
  did; Firefox does not scroll at all to a passage in a skipped section,
  and the page cannot see the link there to help.
- [x] The hero's frame copied each tree's bend through two `subarray`
  views: 3,280 arrays a frame, 0.65 ms of a 20 ms frame at 4x CPU in V8.
  Copied a number at a time (0.05 ms), the same numbers. Too small for a
  paired frame-time test to see (20.3 against 21.0 ms, noise).
- [x] Looked at and left: Inter and JetBrains Mono preloads (both are on
  the first screen, and dropping unused features saves 2%); the two county
  maps inline in the page (integer relative paths already); laying out the
  far sections at idle (15 ms a section at full speed, each in its own
  idle turn as designed; selector matching is 6% of its style time); the
  biophysical figure after `61e01334` (2.6 against 2.7 ms a frame at 4x).
- [x] Show a long section of the plan sooner. A reader page laid out all its
  text before the first paint, and again when the web fonts came: §14 at
  phone size and a fourfold slower CPU spent 652-821 ms of layout on each
  (7,567 objects), and showed nothing until 1.6-1.7 s. The build now gives
  each paragraph, bulleted item, numbered list, table and listing that
  starts below the first 2,400 px its length (`far`), and in Chromium
  site.css skips it, keeping room fitted to the plan's pages (median error
  4-9%), until site.js marks it near (2,400 px off), lays out the rest at
  idle, and lays out everything above the screen a contents link lands on
  before it jumps. §14: first paint 1.14-1.29 s (was 1.58-1.71), the two
  layouts 241-281 and 100-143 ms (670 objects), and the 52 KB listing then
  laid out at idle (about 200 ms). §42 (the bead tables): first paint
  1.17-1.28 s (1.41-1.58), longest task 143-186 ms (380-508). Contents
  links land where they did (208 px, all 18 tried); a dragged scroll bar
  keeps its place to 1 px; no layout shift when scrolling through; passage
  links on screen as before (23 of 24). Not in Firefox, which does not
  scroll to a passage in skipped text, nor WebKit, which landed 280-4,300
  px from a passage in a skipped table; both lay the page out as before.
  Bullets are now drawn inside their item, which may be laid out alone
  (pixel-identical at phone size; at 1440 px under 0.02% of pixels differ,
  by at most 9 levels in 255).
- [x] Send every page as the brotli the build packed. Cloudflare's analytics
  was set to put its beacon into each page itself, so a browser asking for a
  page got it unpacked, changed and packed again: the home page 114-119 KB
  instead of 93, §14 60-62 instead of 49, §42 230 instead of 177, and its
  first byte later. site.js now adds the same snippet (the site's token) on
  franken-forestry.com only, so local builds and tests report nothing, and
  never beside one the edge added. The worker marks the packed copy
  `no-transform`, which the edge honours. Live: each page as the build
  packed it, byte for byte, with one beacon whose report Cloudflare accepts
  (204). Keep the zone's automatic setup on: turned off (2026-12-28, 01:14
  to 01:31 EST) it did not stop the edge adding its beacon, but it stopped
  taking that beacon's reports, which go to the site's own /cdn-cgi/rum, so
  views from about 01:14 to 01:26 (apart from 01:15 to 01:18) may be
  missing from the counts.
  - [x] The not-found page too: the binding answers a missing page with
    the 404 page unpacked, so it went out changed by the edge (and the
    smoke's stand-in beacon failed the injected tag's integrity check in
    WebKit). The worker now sends 404.html.br, still a 404. Live: 1,341
    bytes, the build's own.
  - [x] Browsers that do not take brotli: the edge tells the worker every
    browser takes "br, gzip", so they got brotli unpacked at the edge and,
    marked as packed, the whole home page (441 KB). The worker now reads
    what the browser said (cf.clientAcceptEncoding); they get the edge's
    gzip (123 KB) as before.
  - [x] The smoke answers the beacon itself, so a check of the live site
    counts no visits (it opens about 35 pages a browser). Live checks before
    2026-12-28 02:30 EST were counted.
- [x] Rebuild the browser engine with the road search that answers long
  routes (ff-wk6h). Asked from every junction, the shipped engine refuses
  498 of 4,778 routes (dry and wet, month 1), so a tap at about one junction
  in ten does nothing. Only `fforest-landbase` changes
  (from `7728ec05`); the other five libraries stay at `64c66e95`.
  - [x] Both built on RCH (2026-12-29, after two six-hour waits for disk on
    the workers). The control, the pinned kit through `bun run wasm
    --rebuild`, gave the shipped engine byte for byte; the new kit's Rust
    output through the same wasm-opt gives the new engine, and the site's
    verifier checks that chain against the new pins.
  - [x] Every junction's routes from both engines: the 4,280 the old one
    answered are the same to the metre and the road; the 492 it refused for
    room are answered (246 junctions, the longest 34.5 miles); six asks are
    still refused, the three mills' own junctions, where there is no haul to
    price. The whole county takes 1,230 s against 2,098 s.
  - [x] The page never puts the tract on a mill: a tap or an arrow key skips
    the three mills' junctions. Tested in engine.test.ts, with junctions 115
    and 2387 (refused before) added to the test of routes against a search
    done a second way. The smoke taps 2387 and needs a haul past 30 miles;
    with the old engine both fail.
  - [x] The source download's README names the landbase commit, as
    release.json does now (`landbaseCommit`); the release test checks both.
- [x] Name scripts by what they hold. Bun's own hash also takes in the folder
  the build runs in, so a build of the same commit elsewhere renamed every
  script and returning visitors fetched them all again. Each name now comes
  from the script's bytes and those of every script it reaches (names.ts):
  two folders built from the same source give identical output, all 770
  files.

## Let a landowner use the timber sale calculator (ff-wp-18-r70.1 to .4)

- [x] Give the calculator a menu and a guided new sale (`953f28af`).
- [x] Name a missing sheet, its columns and an example (`ebe30561`).
- [x] Print commands that work wherever the tool was unpacked (`6e65617d`).
- [x] Stop recommending a bid that loses money (`2d1cfd70`, ff-mmx0).
- [x] Show a mistyped option without the full flag list (`983d2f99`).
- [x] List the sheets each question reads and test the list (`013242d6`).
- [x] Offer `timber-sale.zip` on the home page and in the README. The build
  makes it from `tools/timber_sale`.
- [x] Move the README's worked examples to `docs/guide` by topic, with the
  question links on the site.
- [x] Read sheets that Excel has saved (`9c84b9cb`, ff-wp-18-r70.5).
- [x] Run the README's Rust example on a worker. `--settled 230` gave every
  figure quoted beside it: $360 in cash, $1,422 to $2,070 with the forest.
- [x] Run the calculator on Windows with Python 3.14.9. The sale, dispatch,
  replan and guided sale tests passed there.
- [x] Run the portfolio, collections and next-loads tests on Windows with
  Python 3.14.9. The first two passed at `1a510a08` (56 and 61 tests). One
  next-loads test ran past its 20 seconds. All 105 passed at `f2ca2bae`.
- [x] Plan a 13-load shift with two loans. The search used to give up
  because it bounded every loan by the best terms of both (ff-qrhe).
- [x] Plan 20-load shifts without hitting the search limit (ff-dzze). The
  funding steps answer at 22 loads (ff-4nc6).

## Finish the ordered CI fixture (ff-bd-021-6mo)

- [x] Reproduce a false pass from 20 unrelated step names. Check the exact
  sequence, expected exits and shared receipt digests. Preserve each run's
  logs and stop after a timeout so the original job can be reconciled.
- [x] Bind the RCH run to committed source, history and tracker data.
  The staging check refused a different commit, a changed tracker and
  an existing destination. All five report tests passed.
- [x] Apply the same checks to the 14-step WP-00 exit test (ff-bd-029-lw9).
  The old script accepted 14 unrelated names. Check all five gate IDs,
  the original receipt and each reason the hook refused an altered note.
  All 11 report and driver tests passed on Python 3.9 and 3.15.
- [ ] Run `bash e2e/xtask_ci.sh` to the end. It has never completed.
  Record the result on the bead and fix any product failure.
  - [ ] The owner allows it locally (real toolchain cargo, -j 2, a clean
    clone under ~/projects, one at a time). Not started 2026-12-23 23:30Z:
    the clone's volume had 142 GiB free (3.8%) and `sbh check --need 40G`
    reported critical, at a load near 300. Start when sbh passes. Checked
    again 2026-12-24 03:40Z: the clone's volume 57 GiB free (1.6%) and the
    SSD, where the build would write, 86 GiB (2.2%); sbh refuses both. Its
    override flag would pass a shared safety check, so not without the owner.
    Even a full local run leaves BD-021 open for the dsr host. Checked
    again 2026-12-29 05:50Z: 25 GiB free on the clone's volume and 24 GiB
    on the SSD (both 100%); `sbh check --need 40G` still refuses.
- [ ] Retain the WP-00 exit log from `bash e2e/wp00_exit.sh` once the
  complete run passes. Keep its dependency on the CI receipt format.
- [ ] Owner: name a build host for `registries/hosts.toml` and allow a local
  macOS `xtask ci` on `mac-arm64-01`. 617 beads wait on this pair of receipts.
- [ ] Owner: approve the BD-115 selection, publisher contacts, terms and
  mirror account. 504 beads wait on the first live capture.

## Verify what the guided timber sale tells a seller (ff-mmx0)

- [x] Reproduce misleading summaries against the saved JSON report at
  `07805858`. A $100 bid with $200 in costs was recommended. A lead of
  one quarter of a cent was described as $0.00. Two tied bids had different
  worst cases. A misplaced dollar or percent sign could join two numbers.
- [x] Use the exact weighted results before rounding. Distinguish a loss,
  break-even and a positive return. Show tied bids' separate downside when
  it differs. Keep the positive Ridge example and the cash limits intact.
- [x] Reject malformed amounts while retaining valid currency, percentages
  and grouped quantities. Exercise the actual interview, open the resulting
  files again and rerun the calculator tests. At `4ef24f03` all 418 tests
  passed. Ten interviews agreed with the reruns and the saved reports.
  [See the commands and results](../docs/delivery/artifacts/3d7c35627b3ef7e19ebde93ca7f9c7a27315f57291f9415dc1a2b255b4078cac).

## Read the full range of field errors (ff-ybq3)

- [x] Keep the 0.4 ft² starting value and distinguish a 0.3% miss from an
  exact match. Give errors of −73.3% and +55.2% their own ten-point bins.
- [x] Let either arrow start a comparison and Escape return to the summary.
  Clear the axis title and legend on a 320 px phone.
- [x] [Check all 45 comparisons at two widths](../docs/delivery/artifacts/53c2ac7197a7159538279c624fad9e71248c3310d31672471a75a75177b4cf68)
  and measure both charts at 25 widths. At `5af88d36` all 55 tests passed.

## Check the figures in Chrome, Firefox and WebKit (ff-3g44)

- [x] Measure the Firefox tick labels and leave space for the axis caption.
  All 270 readings and 75 browser and width combinations passed at `22e49c9f`.
- [x] Reuse the engine response when the server reports a generic binary
  type. Confirm that the browser downloads it once and runs the comparisons.
- [x] Defer chart redraws until the resize callback ends. Repeat the WebKit
  dispatch test three times and check for missed resize notifications.
  [Browser results](../docs/delivery/artifacts/05b65b316bbf66907a67abef1b430cd516b7bf75a7a363ca1b64d30188ca3ab7)
  cover the local Worker and touch viewports. No physical phone was used.

## Keep the original figure links and worked examples (ff-qax9)

- [x] Compare the rendered home page at `6bbb325d` and `23131e21`.
  Find 20 lost targets out of 74. Check the six refusal examples against
  active registry rows and link M0 through M4 to their separate criteria.
- [x] Retain the three choices for the first cut next to the live optimizer.
  Compare all six prices with the Rust fixture. Check keyboard and touch
  input with scripts enabled and disabled.
- [x] Replay the two rotations through 2075 from saved Rust balances. Check
  diameters, cuts, plantings, surviving trees and both ending totals. Jobs
  `30162926291650842` and `30162926291650937` gave the same 100 annual
  records. Use harvest-day tree counts for stumps, after mortality.
- [x] Hold the engine download and open `#cut` on a 320-pixel phone viewport.
  Keep the preceding chart's height until its first result is drawn.
- [x] Check loss of connection, HTTP 503 and a truncated module at three
  widths in three browsers. In all 27 cases the live controls are disabled,
  the saved amounts stay visible and the first cut still works.
- [x] Let readers open the exact prices when the diagram cannot fit all the
  labels. Check 645 paid logs in 96 tables against the engine. Remeasure
  the page after adding the disclosure. Only the stem gained 41 pixels.
- [x] Recheck the combined site at `6e0310f4`. All 74 previous destinations
  resolve. Three browsers mounted all 19 figures, including the truck.
  The 240 visits to the restored bookmarks, 600 annual comparisons and
  234 first-cut checks passed. The downloaded calculator passed 299 tests.
  [See the local results and Rust commands](../docs/delivery/artifacts/628da0e2ea8b7ba9902b95e23fed69ed4842328948a35f1dd0aff69b67317071).

## Integrate the browser figures and field comparisons (ff-4q1n)

- [x] Rebuild the four FIA and TIGER/Line assets from the public archives.
  Check plot identities, visits and measured endpoints independently.
  The 173 training intervals span 104 plots. The 45 comparisons span
  25 different plots. Keep the three example plots out of both groups.
- [x] Report intervals, plots and repeated tree observations separately.
  The 4,798 growth observations come from 3,616 linked tree histories.
  The median absolute percentage error is 8.7338%. The 8.8% bound covers
  24 of 45 comparisons. At 8.7% only 22 qualify. Explain the road filters
  and the wet-season assumption.
- [x] Include the browser engine and its source distribution in `4ef24f03`.
  Two Rust builds matched before and after optimization. The clean export
  passed 53 site tests and reproduced all 465 files without a sibling project.
- [x] Check narrow screens, keyboard navigation, the software fallback,
  reduced motion, static pages, search, internal links and the full plan.
  The local Worker passed 525 HTTP checks. Chrome mounted 17 figures and
  passed 315 page and width checks. See the ff-4q1n receipt `1f803e43c73108e5`.
- [x] The questions page and the plan's index: the sticky filter stops 14 px
  under the header on a desktop and 24 px on a phone, and the rows scrolling
  behind it showed in that strip cut in half (a phone pass in WebKit, all 19
  screens). While it is stuck the filter now fills the strip with the page
  (`.stuck`, set by an observer in site.js; with the threshold at 1 alone
  a jump between off screen and stuck reported nothing, so it takes 0 and
  1). Its stop also adds the safe-area inset the header grows by. Checked
  by scrolling in steps and in jumps at 390 and 1440 px, Chrome and WebKit.
  Playwright's WebKit draws no backdrop blur, so text shows faintly through
  the bar itself there (90% opaque); Chrome blurs it, as Safari should. Not
  checked on a real iPhone.
  Then, below 1000 px, the bar is solid in the same colour, as the header is
  there: the rows behind it read through it in a WebKit pass over the plan's
  index (16 screens). WebKit 27.2 reports `blur(14px)` as supported and
  computed but draws no blur in headless screenshots, desktop header
  included, so that may be the harness. Either way the phone no longer
  redraws a blur on every scroll frame, and a solid bar looks the same.
  The desktop keeps the glass.
- [x] The questions page shows each guide answer's first sentences, and one
  card opened "No. Today, Forestry calculates cash locally." It now leads
  with what the same answer says Forestry does (`LEADS` in questions.ts,
  which fails the build if its question leaves the page). questions.test.ts
  fails on any card that opens with No, Not, Never, Nothing or None: it
  caught the old lead with the override switched off. The guide itself is
  unchanged. Of the other 119 cards, none open that way.
- [x] Search named no question: Pagefind splits a page into sections only at
  headings with an id, and the questions page had none, so "truck" gave the
  page once, headed "What do you need to know?". Each card's question is
  now an `h3` with an id (`q-` and its words; the job headings carry ids
  too, so their text no longer falls into the question above), and a
  search lists up to six questions that matched (three in the palette),
  best first. Opening one lands on it below the stuck filter, marked in its
  job's colour. Every page's hit also opens at its best-scoring section
  rather than its first: "truck" now opens §17 at 17.7 (1,280) rather than
  17.6 (512), "thinning" §15 at 15.3 rather than 15.1. "truck" went from 4
  hits to 9: six questions by name, then §17, §23 and §42. The smoke
  checks the questions listed, the click and where the question lands.
  Removed two rules in 20-charts.css for `.card.ask`, which only the
  questions page has and which never loads that file.
- [x] The biophysical section's region titles and stories in plain words.
  They came from the tool's showcase output as it wrote them ("Gulf Stream,
  SPB & Hurricane", "negative-NAO Arctic outbreak", "post-fire serotinous
  regrowth"), on the eight buttons, the scene's title and the story under
  it. `WORDS` in figures/biophysical.ts says each in plain words with the
  same facts (places, temperatures, days, species, shares); the data file
  keeps the tool's words, and the frames are the same objects. A test
  fails if a region lacks words, if its region name differs from the
  tool's, or if SPB, MPB, HWA, NAO, anoxia, serotinous, phototropic,
  advection, riverine or windthrow reach the page. Also "phototropism" in
  the comparison table ("leaning to the light"), "LAI" on the light reading
  ("leaf area index") and the "Phototropic lean" milestone ("Leaning to the
  light").
- [x] The laser-survey section's headline said "Mean cell P95 height" and
  its two readings "P95 height". Now "Canopy height, averaged over the
  cells" and "Canopy height"; the note under the figure keeps the exact
  definition, with P95, for a reader who knows lidar. A sweep of the home
  page's visible text (7,146 words, every figure started) for capitals
  found nothing else to change: the rest are agency names in the credits,
  Texas road names (FM 2784), truck and trial labels shown with their names,
  and the refusal codes the agent chapter is about.
- [x] An accessibility sweep with axe-core 4.14 (WCAG 2.2 A and AA rules,
  every section laid out and every figure started) of the home page, the
  questions page, the plan index, a plan entry and a search, at 1440x900
  and 390x844. One rule failed: the twelve truck chips on the haul board
  (WCAG 2.5.3, label in name). Each showed "T01 $690" but was named "T01,
  Chip-n-saw, 25.5 tons, earns $689.52 at Ridge", so a reader using voice
  control who says what they see could not press it. Each is named now
  from what it shows, then the rest ("T01 $690 at Ridge, 25.5 tons of
  chip-n-saw"). A test in links.test.ts reads every named button and link
  on the server's home page (15, the twelve chips among them) and fails if
  a name leaves out the words shown; it fails on the old names. After
  the fix axe reports nothing on the home page at either size. The 404
  axe flagged was the local file server's own, not the site's; the live
  404 and questions pages pass at both sizes. Tabbing through the home
  page at 1440x900 in Chrome comes back to the first stop after 278, with
  no trap, and every stop shows an outline or shadow on itself or its
  parent. Not done: a screen reader.
- [x] The biophysical scene on 8f38465e's v7 data (each tree's survival
  from the Rust showcase, deployed as c2d35161): the beetle year red
  through the pines, the stand down in one direction after the hurricane
  with two standing, charred snags and embers in the fire year, snow on
  the survivors in 2034. The scene read survival at index 24 already.
- [x] `bun test` gets 30 s a test (`--timeout 30000` in the test script),
  not its default 5 s. The tests that start Python ran out of time with the
  machine at load 200 to 280: the calculator's three runs twice, and the
  terminal examples' three runs once (5,008 ms). Python takes 0.7 to 1.4 s
  just to start at that load. A hung test still fails; no assertion
  changed.
- [ ] `Trees.hertz` and `Trees.blow` in the machines crate are not called by
  the page: each tree's natural frequency, and a new wind on solved trees.
  Not wired: a sway frequency on the hero's reading card is a craft detail
  a landowner does not use, and a wind control would be a new control on
  the hero. Left for a figure that needs them.
- [x] The rotation figure shows the thinned and unthinned acres with the same
  trunk diameter (11.4 in in 2036, really 11.45 and 11.35), because the
  `forest_stand` example is one cohort of 220 identical trees: a thinning
  from below has no smaller trees to take, so the mean stays at 10.0 in. The
  engine is not at fault. On plot 55 (56 measured pines, the hero's acre) the
  2026 thinning to 80 ft² lifts the mean from 8.6 to 10.8 in, and the same
  134 trees an acre then grow 3.14 in over ten years against 2.37 in left
  alone. Give the example stand a spread of diameters, or export the figure
  from plot 55. The fixture is shared with the ff-wp-05-5uf.5x tests, so this
  needs their owner.
  - [x] The figure is plot 55 now, grown by the engine the page downloads
    (`fw_grow`): the build draws its first year and the page grows both
    acres again in the worker. Thinned in 2026 to 80 ft² and left alone,
    both cut in 2041 at 31. The thinning takes 288 of 422 pines and 46 tons,
    the smallest first, and the trunks left average 10.4 in against 8.4; in
    2036 they are 13.8 in against 11.0, all sawtimber against 76 of 159
    tons. Cut in 2041 the thinned acre has given 196 tons, 151 of them
    sawtimber, and the other 180, 131 of them sawtimber. Each dot is a tree
    at its own trunk's width, with a stump for each tree cut. The engine
    refuses planted seedlings (outside its fit), so the figure follows one
    rotation, not two. The shared `forest_stand` fixture is untouched; the
    figure's old export (`web/tools/rotation.py`, `model/rotation.json`) is
    gone. Four planted faults (chart past the harvest, no thinning stumps,
    no clamp on a tree's spots, a cut that leaves trees) each fail a test.

## Compare national layer support and sampling error (ff-wp-03-bmd.47)

- [x] Cross-check the 629 estimates against the FIA table and the
  original national ranking. Reconcile plot counts, evaluations,
  historical codes and the 40 state coverage totals.
- [x] Put the two questions side by side in the current atlas.
  - [x] Show the joint presence of all seven grids, a lidar footprint
    and a positive mapped road distance in the same reporting area.
  - [x] Require a nonmissing relative sampling error at or below 20%
    for each of acreage, volume, growth and removals. Let readers
    change the cutoff and inspect missing estimates and plot counts.
  - [x] Reconcile both tests, either alone and neither by state and
    in the full study. Keep each area's FIA evaluation and text code.
- [x] Verify lookups, filters, keyboard navigation, desktop and narrow
  views. Check the actual download against the captured rows. Document
  the denominators and their limits without assigning plots to land.
  - [x] Test the new panel in an isolated atlas. Compare four SE limits
    for each of 40 states and the country. Check the 629-row JSON and
    the 12-row intersection, including all four estimates, plot counts,
    leading zeros, empty results and missing values. Check the 390 and
    320 pixel layouts. Chrome passed 17,425 assertions across the panel
    and supporting maps, with no HTTP requests or page exceptions.
  - [x] Select each reporting area in turn and compare all 2,516 visible
    rows with the source table. Check error labels, units, missing values,
    historical codes and plot counts independently of the download. The
    expanded 26-activity map trial passed 18,054 browser assertions.
  - [x] Repeat against the root files and the released source archive.
- [x] [Rebuild the two CSVs](../docs/delivery/artifacts/1b5186e622818227c3efa5d1102aadfe03c29ab337896f211bd0ef1b73771d59).
  All 12 FIA reports and 13 spatial summaries produced the retained
  tables byte for byte. The 20% limit selects 13 reporting areas.
  Twelve have all layers, with 19,148,425 estimated timberland acres.

## Stress-test the mapped trip to a candidate mill (ff-wp-03-bmd.46)

- [x] Inspect the existing in-state results. At 5752816010602 the mapped
  trip is 123 m and the two unpriced gaps total 6,301 m. In 10 records
  the gaps exceed the mapped distance. Keep all existing values.
- [x] Fix the comparison rules before computing the alternatives.
  Use all 1,357 reference points and all 52 active-flagged registry
  candidates coded 321113 in Louisiana or Texas. Keep 2025 TIGER
  primary and secondary road vertices and their original state snaps.
  Distances are in metres on GRS80. Use the original 25 km origin
  and 10 km mill cutoffs and undirected edges. Join the two states
  only at identical published vertices. Never bridge a crossing.
  - Compare the original state-only result with the minimum over the
    two-state network, then rank that same network by mapped distance
    plus the two straight gaps. Enforce the original no-trip rule at
    a shared endpoint. Resolve equal scores by mill gap and registry ID.
  - For the last ranking, omit the selected destination, all candidates
    within 1 km of that location and all sharing its snapped vertex.
    Test a substitute under the same distance rules. Distinct locations
    need not mean independent owners. Report missing choices explicitly.
  - Price only positive mapped road lengths at a supplied truck rate
    and payload. Never impute road access, handling, product acceptance,
    a commercial bid or a cost across either gap.
- [x] Check the archived source files, rebuild the networks, verify
  distance optimality and the original choices. Preserve all eligible,
  disconnected, excluded and coincident candidate rows.
- [x] Reconcile alternatives, omissions, gaps and changes of destination
  independently. Check paths and summarize sensitivity by district.
  - [x] Rebuild and replay 41,607 in-state and 70,564 two-state distances.
    Check optimality for all 104 roots. Reconcile the 5,428 decisions,
    40 regional summaries and 1,385,032 vertices of 2,581 paths.
    A shared road vertex on one activity still has no price.
- [x] Connect the evidence to the single field atlas. Test desktop and
  narrow layouts, the gap warning, the missing route, distinct backups
  and cost arithmetic. Document actual support, assumptions and replay.
  - [x] Exercise 26 records including the ten long gaps, two changes
    of destination and the coincident endpoints. Verify the downloads,
    support, replacement and original rounding in Chrome. Pass 520
    assertions with 48 local scripts and zero HTTP requests.
  - [x] Check all 1,357 records in the integrated release, including
    the extra 10 km filter (367) and the seven cross-state substitutes.
- [x] [Verify the trip comparisons](../docs/delivery/artifacts/ba068a6e92b8f82c7fc2688e13783e22154fe4bc2e7ddf269e699259d0240d7d).
  The full browser run exercised all four route choices for all
  1,357 activities, including the record without a priced route.

## Inspect the treatment evidence at field scale

- [x] Publish a single current guide and offline catalog (ff-wp-03-bmd.37).
  - [x] Inspect the active sources and previews. Initialize local Eidetic
    Engine tracking and verify the repository instructions are unchanged.
  - [x] Check references, preserve all cited originals and archive abandoned
    previews with an inventory of the original locations and bytes.
    Four retired directories contain 13 files. SHA-256 unchanged across 12
    retained map, table and manifest files. See the [field guide](../docs/timberland/README.md).
  - [x] Connect maps, tables, uncertainty, replay steps and dependencies.
    Check every published link and test keyboard and narrow-screen access.
    - [x] Rebuild the 629-area cutoff from 2,748 FIA codes and compare
      all 40 state summaries. Check the original maps in Chrome. The
      supporting-map run matched 10,693 displayed rows across 17 measures,
      623 mapped codes and all 1,357 records in both regional viewers.
      It passed 10,729 assertions with no HTTP requests. The full field
      catalog and its downloads have separate checks below.
    - [x] Assemble the six-record test set. Replay the activity packages
      byte for byte, including 41 annual classes and measured profiles.
    - [x] Pass 74 headless assertions on all six activities with no HTTP
      requests. Inspect maps, transects, the chart and the mobile guide.
    - [x] Expand the local check to 11 records. Pass 103 Chrome assertions
      with no uncaught exceptions or HTTP requests. Inspect the acreage
      bars, overlapping records, time ordering and six comparison screens.
    - [x] Compare filtered records by activity, district and year. Check
      all ten measures, paired support, missing and zero values, quartiles
      and district exclusions. Pass 216 Chrome assertions including two
      renderer changes on 11 records and 16 photographs.
    - [x] Check the retained maps and their indirect links. Bind six
      nested files through 40 local links across seven supporting pages.
      Require the complete data in an isolated staged review. Exercise
      the read-only verifier on 11 activity packages, 11 rasters and two
      eight-frame sequences. Verify 29 of 29 local script requests.
    - [x] Export the selected filters and activity IDs, full-precision
      values, source digests and a reason for each unsupported record.
      Check a real browser download and mixed and zero support.
    - [x] Include a reproducible source archive on the data disk. Check
      each member against the catalog. Rebuild the 26-record test atlas
      without the original checkout. Pass 162 GIS and 20 JavaScript
      tests from that extracted copy. Reproduce the ZIP and pages.
    - [x] Repeat the source-only reconstruction against the published
      files and pin the source archive in the retained receipt.
    - [x] Verify the full inventory against the tables, then check every
      activity in Chrome. Replay the current files before release.
      - [x] Reproduce the 1,357 activity scripts (4,161,297,164 bytes)
        and the separate annual array for all 899,614 native locations.
        Replay all 41 raw years and the eight history tables. Check
        field, area, road and second-survey data in 25 successful runs.
  - [x] Put all 41 annual classes and nearby comparisons in the current
    interactive view. Mark gaps between the survey and the operation.
  - [x] [Check the published edition](../docs/delivery/artifacts/c7dbff9bb6b5ccf4888cca9db90086e79ee01496a9ce598fc0ceddb971088d3d).
    Match all 143 ZIP members to source commit `2c628ba1`.
    Reproduce all four files from both the checkout and a fresh
    extraction. Chrome passed 34,588 assertions on the root copy,
    including 1,357 activities, 10,856 frames, 13,654 local scripts
    and four guide links. It made no HTTP requests and reported no
    uncaught exceptions. From the ZIP, all 202 GIS and 33 JavaScript
    tests passed. Isolated Python passed 121 and skipped 81.
    WebKit at 320 pixels and Firefox at 390 pixels each matched
    107,723 height counts and 500,733 annual rows across all signal
    and spatial filter combinations. Check repeat counts for removals.
- [x] Measure topography and canopy returns (ff-wp-03-bmd.38).
  [Retained measurements and replay results](../docs/delivery/artifacts/67c943e920ba6f5a95152592e2b3715d4a347bb74aaf8771ba11e40c0e15708d)
  cover 1,357 activity polygons. The interpolator predicted 12,657,967
  of 12,659,527 held bins with 5.02 cm mean absolute error.
  - [x] Compare activity polygons with actual work-unit geometry, acquisition
    windows and publication dates. Distinguish partial, absent and full support.
    Of 1,357 polygons, 1,337 fit within one unit. For 2024 completions, 121
    of 125 fit fully in an earlier acquisition and four only partially.
  - [x] Resolve the eight work units to USGS block-specific EPT projects.
    Verify the older delivery suffixes and the Bayou Nezpique B1 project.
  - [x] Traverse the public EPT hierarchy. Verify each point count, file,
    projection and acquisition reference. Keep downloads on the USB disk.
    - [x] Replay 27,575 tiles for the 2024 sample. The dated expansion added
      34,660 files. The remaining 248,720 tiles bring the total to 310,955.
    - [x] Recover the interrupted full clip batch. Isolate the prepared
      geometry index per worker, then compare all saved clip bytes with
      freshly decompressed tiles, including zero-length intersections.
      - [x] Recompute the EPT traversal and reconcile 312,824 source
        objects including 310,955 point tiles with 15,325,382,450 points.
      - [x] Rehash all 94,216,185,338 source bytes and reconcile the clip
        index. Reproduce the three tables and the acquisition manifest.
        SHA-256 `af27d0a6968b29f42e7aefc63120df1ecee14a2c43522c4cfe2199f40c11b854`.
      - [x] Finish all eight surveys. Count 13,030,907,058 buffered
        observations across the activity clips, including overlaps.
      - [x] Replay every LAZ source and compare the saved point bytes.
        Keep the completed six-survey prefix and replay Neches B2 and B3
        from the start. The joined 668 lines match both full reference
        logs. SHA-256 `99f7c67dbf88ad75231a9f72ae2f722c3613890e9a5853d340fc39d78342d630`.
  - [x] Reconcile additive point counts for the 2024 records first, then all
    288 dated records and all documented years. Retain the input manifests.
    - [x] Rebuild all three selection manifests from their EPT hierarchies.
      `atlas_verify.py --files --cohorts` finds 27,575, 62,235 and 310,955
      unique tiles. Check the recipient IDs of shared tiles and preserve
      the distinct clip counts of 32,310, 75,474 and 405,162.
    - [x] Require every selected archive and raster before replay. Reject
      duplicate IDs, missing outputs and capture-only skips. Compare the
      read-only path on 21 primary records across all eight projects and
      all 42 supplementary records, including eight with no supported cells.
    - [x] Rebuild the 288 dated surface archives from the clipped returns.
      The second pass reproduced all 288 files byte for byte.
    - [x] Replay the full set of surfaces and section archives. Check
      1,054 previous and 303 new results against the published field
      table. Recover a second run with 1,004 completed activities and
      two disjoint sets of 177 and 176. All 1,357 sample sizes, validation
      counts and hashes agree on both passes.
    - [x] [Replay all eight surveys again](../docs/delivery/artifacts/d5742107082c29aca3fe8a837d65de19f6f7bb29d8c0f969552d9a5a705e3aa9).
      Match all 668 point log lines. Check the interrupted 1,128 records
      and resume the final 229. All 2,714 hashes match. Rehash all 5,428
      activity files and the annual array. This checks reproducibility only.
  - [x] Withhold ground observations and check terrain interpolation before
    reporting heights. Keep ground support, coverage and exclusions visible.
    All 125 records completed in 2024 have structure measurements. Of 895,185
    test bins, 895,100 have a prediction with 4.72 cm mean absolute error.
  - [x] Compare local estimates with the seven USGS elevation tiles and
    document differences in spatial support and potential shared sources.
    - [x] Reopen 180 GeoTIFFs. Verify 11 bands, coordinates, missing data,
      counts and shape. Test planar interpolation and the 3 m to 30 m joins.
    - [x] Recompute 1,357 rasters. Check all 41,869,447 centers with
      a separate interpolation implementation and verify all 90
      uncertainty rows against signed residuals and held bins. Of
      41,377,246 fitted planes, 238,746 reach farther than 8 m.
      Inspect bin counts, fit radii, missing height reasons and DEM
      gaps on the map and verify the added columns in a strip download.
  - [x] Verify all 5,428 activity files and the annual array. Reconcile
    405,162 clips, 312,824 objects totaling 94,216,185,338 bytes and
    418,508 native center memberships against the portable field tables.
  - [x] Reconcile native-grid histories and compare dated activity cohorts.
    Publish a reproducible field-scale view with explicit evidence limits.
    The separate history reader checked 222,548 zone-years. The structure
    comparison matched 8,142 contrasts and 418,508 native memberships.
    Verified the published source bundle and all atlas asset digests.
    No independent ground truth, causal effect or growth calibration.

## Test actual coverage across work-unit boundaries (ff-wp-03-bmd.45)

- [x] Audit all intersections and freeze the [comparison rules](../docs/timberland/README.md#where-a-second-survey-can-help)
  for the 42 records with two surveys. Include the two with less than
  half support. Keep the existing survey selections unchanged.
- [x] Traverse each second survey and verify the tile inventory. Reuse
  checksummed archives. Retrieve only missing public objects on the USB drive.
  Six work units use 4,131 objects, 967 shared with the first pass.
  Replay 4,040 tiles with 200,022,630 uncut point records.
- [x] Rebuild clips and surfaces. Replay all bytes including empty clips.
  Match all 4,531 clips and 42 surfaces, then all 42 section archives.
- [x] Calculate joint support, paired terrain, height and cover on both
  masks. Verify boundaries, denominators, dates and gaps independently.
  Reconcile 2,436,553 centers including 471,785 second-only measurements
  and 125,539 with both. Check the inset separately. Survey inventory
  SHA-256 `427cb2c3dff94c70d505421eb7f7fe55c23a7f36246662d64275c0b788615a9e`.
- [x] Verify both sets of points in the same view. Independently read
  139,555,445 second survey memberships for 3,668,150 drawing samples.
  Compare all 84 scripts, dates, clips and profile bins against the CSVs.
  Sample inventory SHA-256 `d0ca6b843cdedb87daf9bbfa12938dc49bfc9541cb7694b24bcc1cec3976f705`.
- [x] Publish coverage and disagreement in the current atlas and guide.
  Check all 42 records and the 1,315 records with one survey.
  - [x] Check all 42 switches in a 59-record isolated selection. Pass
    446 Chrome assertions including empty samples, both survey periods,
    shared chart scales, invalid bookmarks, the Sabine profile and its
    download. Read all 161 scripts with zero network requests.
- [x] [Check the second surveys](../docs/delivery/artifacts/04a3f30cee32817dbd083745632f3d0d90dd99bc9e725e996173820dfe581f1b).
  Exercise all 42 switches and the other 1,315 single-survey
  records. Keep the 471,785 centers supported by the second survey
  alone separate from the 125,539 supported by both.

## Inspect measured point profiles (ff-wp-03-bmd.40)

- [x] Apply the same flags, classes and ground support as the 3 m products.
  Reconcile bins, first returns and thresholds against those products.
  Six profile controls exercise class and height bins, the sample cap,
  incomplete ground, input order, clip identity and surface identity.
- [x] Calculate the height distribution of all eligible returns before
  drawing a bounded spatial sample. Check position, elevation, return
  number, class, strip, precision, masks and deterministic replay.
  - [x] Independently check order statistics and original fields for
    480,000 displayed returns in four activities. Exercise six controls
    including the native WGS84 Albers grid, empty source intersections,
    changed tie order, flag exclusions and coefficient rounding.
  - [x] Extend the independent reading of the clips to every activity.
    Match the combined clip, surface and section digest to the report.
  - [x] Check the 29,854 typed arrays in the 1,357 activity files against
    the original surfaces, DEM, section archives and CSVs. Verify
    162,638,314 sampled returns, 45,960,221 annual labels including
    masks, 12,069 terrain bins and 1,356 activities with routes.
- [x] Link the interactive profile to the selected survey and activity.
  Make transect direction, width, distance and height scale legible.
  - [x] Test both directions, empty strips, keyboard selection of a return,
    movement from the surface, camera rotation, elevation and height.
  - [x] Draw an arbitrary line. Check reversal, shifts and the full
    3 m grid independently of the plotted sample and return filter.
    The Calcasieu test strip includes 2,876 sample points, 648 centers
    and 57,046 first returns. Inspect the cutaway and aerial overlay.
  - [x] Save all strip centers with their annual location keys.
    Check the 648 downloaded centers against the original GeoTIFF
    and all 656 annual values against 16 rows of the history table.
  - [x] Hold camera, scale and strip fixed across survey dates.
    Reopen the earlier Sabine cloud from its address. Check both sets
    of 237 centers and the 1,287 and 1,787 plotted returns.
  - [x] Include every acquisition with sample denominators and clip digests.
- [x] Check exact activity links, keyboard movement and narrow views.
  Document unsupported areas and why return counts cannot count trees.
- [x] [Recheck the profiles](../docs/delivery/artifacts/6e90c2e4e43f2ef84798784b524c2402a332c5ed0078a9b7778d7cff2892a35a).
  The independent reading reconciled 13,030,907,058 buffered
  memberships and 162,638,314 sampled returns. The ordered clip,
  surface and point-section digest matches the field report.

## Inspect dated aerial imagery (ff-wp-03-bmd.42)

- [x] Reuse the two public activity layers. Keep FIA locations out of all
  requests. Check digital coordinates at each polygon vertex.
- [x] Capture 45 catalog replies and identify eight campaigns per study
  area. Keep the named tiles distinct from low-resolution overviews.
- [x] Read and replay 24 GeoTIFFs at three locations across all campaigns.
  Check masks, four bands, 1 m grid and the 2021 delivery date mismatch.
- [x] Retrieve the remaining bounded windows and verify all 11,208
  export addresses against 952 source image objects. Rehash offline.
  The second offline decode reproduced the image inventory SHA-256
  `47af65ca31419f049cdca53fc31d0d90d4daa798db75483c3469046366e16b55`.
  Of 8,315,128,800 positions in the export rectangles, 2,139 lack values.
- [x] Match USDA acquisition polygons. Preserve missing, ambiguous and
  cross-year dates. Check temporal order against the reported activity.
  Recover 4,334 features from 109 replies and check 1,013,679 points.
  Of 10,856 campaigns on activity polygons, 624 span multiple dates.
  The dates alone bracket 1,230 activities.
- [x] Expose dated true-color and color-infrared views with effective
  scale, cloud and alignment limitations. Verify the current atlas and
  document exact source coverage, including partial observations.
  - [x] Reproduce the first 24 four-band frames, dates and tables.
    Check day pairing, empty zones and district omissions in 18 tests.
  - [x] Rebuild the complete request plan, calendar and comparison
    zones offline. Count 624 multi-day views in 481 records and
    108 Louisiana views with dates outside their campaign year.
  - [x] Exercise all 16 frames in the two-record viewer sample.
    Verify four-band values against the GeoTIFFs and test linked
    inspection, swipe, bad files and every method in Chrome.
  - [x] Follow one point through eight flights. Compare with its 3 m
    center, 900 positions in a native 30 m pixel and 41 annual classes.
    Check all eight 121 m RGB crops against the original images, a
    downloaded JSON file, a restored link, a damaged frame, cancellation
    and date coverage independent of image coverage.
  - [x] Verify all 10,856 frames from the packed bytes, including
    masks, calendar, SHA-256 and regional support in the browser.
  - [x] Specify the [overlapping image check](../docs/timberland/README.md#do-separate-exports-show-the-same-ground-the-same-way)
    before comparing color values across activity exports. Keep all
    752 pairs, even the 50 without a shared 1 m center.
  - [x] Reconcile 1 m and 3 m counts from the two masks against
    the area tables. Repeat with the packed frames. Preserve gaps,
    request differences, acquisition days and disagreement counts.
    - [x] Match all 752 pairs with independently windowed masks.
      Count 18,902,883 shared positions at 1 m and 2,100,355 at 3 m.
    - [x] Recompute all 6,016 rows from the GeoTIFFs. Of 151,223,064
      paired positions, seven are missing on both sides. All four
      bands agree at 151,223,057 comparable positions. Retain the
      400 rows with no 1 m centers. Manifest SHA-256
      `dc96b41493e47fb8b69c29dc8e3446101df0101038c2ab2dd65336a846fccf78`.
  - [x] Link each example to the same ground in both activities.
    Verify the measured values and links in the local viewer.
  - [x] Specify the [image displacement check](../docs/timberland/README.md#how-much-could-a-three-metre-displacement-matter)
    before calculating shifted measurements.
  - [x] Compare the baseline and four 3 m offsets on exactly the
    same valid dates and centers. Check boundaries, denominators,
    lost support and sign changes independently from display bytes.
    - [x] Seven tests cover the comparison, including the drop from
      weight 500 to 499, missing days, axis reversal and strict zeros.
      Both real example rows replayed from TIFFs and from display bytes.
    - [x] Replay all offsets from the original GeoTIFFs. Keep all
      1,132 main comparisons. Of these, 188 have less common weight
      and 26 ranges span zero. Alignment manifest SHA-256
      `55ea659c0a95a53ec2aa017190e54463800da282754ac1bc413e9b7a5370b2d2`.
    - [x] Check all five lookups from the packed frame bytes.
  - [x] Expose the results by activity and group alongside the
    original, unchanged primary comparison.
    - [x] Show main and common support, ranges crossing zero, median,
      95th percentile and maximum by activity, district or year. Save
      all five positions alongside the original contrast. Match the
      two sample groups to the independent CSV in Chrome. Pass 729
      assertions on 26 activities with all 48 local scripts and no HTTP.
- [x] [Recheck the photographs](../docs/delivery/artifacts/0302039d156c3d57c3442598516b7823a3896620e630e50058a9d52264d386ee).
  Compare 6,016 campaign rows. Keep the seven missing positions,
  151,223,057 comparable positions and 16,802,840 nested positions
  distinct. Chrome checked 11,232 links into the two records.
  Recompute all five offset readings and verify the 11 group summaries.

## Compare changes on photographs with the same flight dates (ff-wp-03-bmd.43)

- [x] Set the [selection and comparison rules](../docs/timberland/README.md#comparing-the-same-ground-on-dated-aerial-photographs)
  before computing outcomes. Check date coverage separately.
- [x] Recompute the footprint and nearby exclusions. Check overlap and
  the inside and outside dates independently on the shared 3 m grid.
  - [x] Compare 112,438 direct distances with the region masks. Keep
    the 127 activities without a later campaign. A separate earlier
    comparison is possible by date alone for 1,248 records.
  - [x] Reproject the original vertices and reproduce both sets of
    outlines and 15 m insets. Verify the exact differences at four
    footprint centers and 610 inset centers across 115,487,900 positions.
- [x] Retain valid counts, both component changes, per-date strata and
  unsupported activities, including reasons. Test the earlier period.
  - [x] Keep 10,856 dated photographs, 8,142 activity and rule rows,
    8,067 strata and 176 summaries. Check that the components reproduce
    all 1,132 main results. Of these, 1,029 also support the earlier
    period. Photo manifest SHA-256
    `d19ae67ef3b2cfbff9babc08fe854d964fe9e74535cc1969e33e1525715bffe0`.
  - [x] Inspect the 249 opposite signs between interior change and
    matched contrast. Let readers move from the plot to the actual
    images. Check the Kisatchie example, slider, pointer, downloads
    and phone width in the 26-record trial (765 Chrome assertions).
- [x] Compare four changes in assumptions and the earlier period. Replay
  individual records and summaries. Make the results accessible offline.
  - [x] Keep the independently supported counts and the two means on
    common records side by side. Check the downloaded paired differences,
    medians and district exclusions against the separate summary CSV
    for all five alternatives. The 26-record trial passed 703 browser
    assertions, including 16 frames and the 320-pixel comparison layout.
  - [x] Repeat for all groups in the complete release and document how
    support changes between the main and alternative comparisons.
- [x] [Recompute the matched comparisons](../docs/delivery/artifacts/35e8a4759bda9d3b9725f05b3b2895b301d0a8285267240ed6414fe4a2f586c7).
  Check all 11 groups and five alternatives. Of 1,132 supported
  comparisons, 249 have opposite signs for the interior change and
  its difference from nearby ground.

## Relate earlier or later structure to the same native pixels (ff-wp-03-bmd.41)

- [x] Fix the [comparison protocol](../docs/timberland/README.md#comparing-structure-within-one-reported-activity)
  before computing contrasts. Keep partial coverage and timing identifiable.
- [x] Rebuild activity membership, dates, first-return summaries and the
  strict gap screen from portable inputs. Save successive exclusion counts.
- [x] Check primary and five sensitivity definitions, including shared
  centers, full coverage, balanced terrain and the wider time window.
- [x] Recalculate the differences independently. Verify district omission,
  equal activity weights, timing boundaries and missing values.
  Reconcile 8,142 contrasts, 418,508 memberships, 2,511,048 flags and
  41,869,447 survey centers across 1,357 GeoTIFFs. Replay SHA-256
  `93e6d545edfffb17a1008717125743a08c647aa095fde620dd86e2b2b3a6d215`.
- [x] Publish the tables in the guide and current atlas and record the
  exact supported denominators and limitations.
  - [x] Pin the full comparison and measurement inventories before
    reading their tables. Repeat the 1,357-raster check. Document the
    six methods, 336 earlier and 246 later comparisons, uneven terrain
    and the six later clearcuts. Check the 59-record isolated catalog.
- [x] [Check survey timing and common support](../docs/delivery/artifacts/4f5437e30d2d2f21e21564799ff48e3fe220b889897de242179f86377869fcfa).
  Use the 336 earlier and 246 later surveys that support the
  primary comparison. Keep the 100 that overlap the completion year
  outside these ordered groups.

## Check the meaning of reported treatment acreage (ff-wp-03-bmd.44)

- [x] Identify a case where reported and rasterized area differ by more
  than twofold. The 2012 Winn record AC1861343010602 reports 74 acres
  and covers 12,488 centers on the 3 m grid.
- [x] Reconcile both original public feature layers with every activity.
  Verify dates, units, multiplicity, reported values, parts and holes.
  Match 746 and 611 source objects, including all 251 reporting units.
- [x] Compare ellipsoid and projected areas. Account for overlapping
  activities, distinct ground, and the area represented by 1, 3 and 30 m
  grids. Check the discrepancy against the original attributes.
  Count 88,512.07 distinct mapped acres. Of these, 4,534.57 acres
  appear at least twice. Preserve all 24 twofold discrepancies.
- [x] Publish the evidence, verify area sums and explain which denominators
  are appropriate. Retain all reported values and show them beside the
  mapped measurements in the current viewer.
  - [x] Reproduce the five tables and manifest byte for byte. Verify
    membership sums, all 752 positive area pairs and the grid counts.
  - [x] Exercise the source warning for both Calcasieu and Winn. Verify
    the 23-record overlap list, the reporting-unit filter and the three
    differently scaled grids in the local browser selection.
  - [x] Recompute repeated ground inside a search. Reconcile the full
    set and 930 commercial thinnings separately with the region table.
    Test ground covered by three polygons after dropping any members.
  - [x] Cross-check all 1,357 records against the completed structure
    table. Retain both 3 m masks and verify each difference by location
    and direction. Count 39,799,805 distinct survey centers and
    39,799,807 distinct image centers.
  - [x] Exercise the four footprint differences in a 19-record browser
    check. Inspect the coordinates and causes at 4600676010602. Pass
    261 assertions with all 37 script requests local.
  - [x] Verify the filters and activity links in the current atlas.
- [x] [Verify area and overlap](../docs/delivery/artifacts/7f4c83b9d03f7fe7308443a4ff070b56ba9749ee4534e1c7328505de98c58d58).
  Reconcile 94,051.4 reported acres, 93,114.72 summed mapped acres
  and 88,512.07 distinct mapped acres. The measurements cannot
  establish what acreage the crew treated.

## Recover the longer treatment history (ff-wp-03-bmd.39)

- [x] Pin 41 USFS LCMS annual releases. Reread the three existing archives.
  Check resolution, projection, extent, band classes and checksum before use.
- [x] Sample native 30 m locations inside and near the polygons. Exclude
  every recorded footprint from the comparison area. Record empty support.
  - [x] Rebuild 397,831 distinct inside locations and 501,783 outside.
    Eleven annuli have no eligible center. Carry all 78 alphanumeric IDs.
  - [x] Read 1994, 2010 and 2023–25 at all 899,614 fixed locations.
    Reconcile the original 1,255,524 cell-year memberships, including
    all 36,015 tree-removal observations across the three common years.
- [x] Reconcile the 2023–25 series cell by cell. Compare adjacent changes,
  repeated detections, distinct places, wildfire and growth.
- [x] Stratify by activity and year. Keep the 2026 observation boundary
  explicit. Assess edge and timing sensitivity with fixed denominators.
- [x] Include annual detail in the tables, tests, guide and retained replay.
  [Complete native and independent CSV checks](../docs/delivery/artifacts/6be9e73736fa6f4642f5e313d516aefd64ccac0e33da209090572383fdb8b895)
  at `6d40a0b4` cover 41 years and 1,357 records. The 73 activities
  completed in 2026 have no completion-year classification. All 64 tests
  passed under GIS. The isolated run passed 48 and skipped 16 GIS cases.

## Trace repeated signals to the same cells (ff-wp-03-bmd.36)

- [x] Read each captured LCMS grid. Verify the coordinate system, pixel
  alignment, dimensions and support masks before joining cell locations.
- [x] Reproduce 4,071 polygon-year counts. Check the eight possible removal
  histories and the treatment-level timing results against the earlier exports.
- [x] Distinguish repeated classifications on the same ground, separate
  areas in one polygon, and overlapping records. Count unique locations.
- [x] Check the 2024 cohorts and make the cell histories inspectable offline.
  Retain the measurements and replay evidence.
  [Two byte-identical reconstructions](../docs/delivery/artifacts/98fab4ba23229cba743e0d11cca3acf28daf547ab24d0b8d785ddba4de01b16e)
  produced 397,831 distinct locations. Of these, 20,367 occur in multiple
  records. All 37 ingestion tests and 1,381 browser assertions at each of
  three widths passed. Open `national/overlap.html` on the USB disk.

## Compare treatment dates with annual removal signals (ff-wp-03-bmd.35)

- [x] Reread all 124 USB captures (16,003,731,081 bytes). Reproduce both
  pages, both tables and the manifest at the original hashes.
- [x] Preserve activity IDs, calendar completion dates and native pixel
  counts. Keep missing grids and unsupported polygons distinct from zeros.
- [x] Reconcile the 288 completion-year observations. Compare adjacent years
  within the same activity IDs and show the incomplete windows at both ends.
- [x] Replay and test the portable reader. Retain the exact cohort counts
  without making a causal claim or assuming the records describe separate stands.
  [All 31 ingestion tests passed](../docs/delivery/artifacts/95056c7928ae3d2d299d9ae34b8dc6d15db4c534c5e644fc2ba34636ea7b1227).
  There were 207 supported before pairs and 206 after pairs. Fourteen of the
  36 clearcuts completed in 2024 met the half-polygon threshold again in 2025.

## Move from public screening toward stand calibration (WP-05)

- [x] Bind fits to the frozen FIA holdout (ff-wp-05-5uf.56).
  - [x] Reproduce substitution of a disjoint manifest and deletion of held-out rows.
  - [x] Validate both inputs, cut, capture roster, edition, digest, lineage and
    pair identity in growth and mortality. Check candidate registration too.
    [Growth results](../docs/delivery/artifacts/0adaa6ba7f5b64ea9b61a4db0f68b9985d3cfbba7483537133f8a41c8016f936) at 17d5ae65 record 280 passes and four ignored tests.
- [x] Compute county water balance from supplied Daymet cells (ff-wp-05-5uf.57).
  - [x] Check the Hargreaves reference calculation, fractional cell coverage,
    missing days, the leap-year calendar and measurement interval endpoints.
    [Ingest results](../docs/delivery/artifacts/40acea7ad0941e0c563835376b5061fcfe04cce1182f8777150ae34f1260b731) at c32b3f89 record 439 passes and four ignored tests.
- [x] Compile remeasurement pairs in quarantine (ff-wp-05-5uf.58).
  - [x] Select evaluations by publication cut and verify the snapshot roster.
  - [x] Resolve plot ancestry, deduplicate visits and exclude held-out lineages.
  - [x] Preserve nonpositive increments, status and source units. Keep raw
    identifiers and key material out of the crossing and diagnostics.
  - [x] Reproduce the metadata leak, then test the refusal on six text paths.
  - [x] Reproduce all three synthetic files, 64 shuffled panels and the four-state
    roster. Run the 12-step logged replay at `8049786b`.
  - [x] Re-read both corpora and the pre-outcome manifest through S0.
    [Producer and consumer results](../docs/delivery/artifacts/7c55bbcabb9a6064cc932568ba2d2b9f640cc84297a8d762361ed94c621d789e)
    cover 482 ingest tests, three opt-in Poppler tests and 523 growth tests.
    Cross-account custody and the live FIADB dialect still require review.
- [x] Validate TreeMap stand priors before sampling (ff-wp-05-5uf.59).
  - [x] Test wrong stand, wrong design, missing support, component validity
    and valid assimilation through the public entry point at R=1 and R=8.
    [All 31 integration tests passed](../docs/delivery/artifacts/11128c9ad85e2f9b9a0c923893ec48f0f7c55fbc771f77a52666d5e3a4c436cf) at d94e3427, including a 512-draw comparison.
- [x] Keep single-replicate and aggregated recovery diagnostics consistent
  (ff-wp-05-5uf.75).
  - [x] Replay mortality sensitivity replicate 6 with its two fit
    digests. Check the convergence flag separately from the joint statistic.
  - [x] Refuse to count a missing required fit. Keep mortality sensitivity
    outside the four acceptance tests. Verify retained replicate records.
    [Both original failures and the release rerun](../docs/delivery/artifacts/7250e22f2e85b3c35ce51e7650f9e817a09417c2bb6cd930e265ff20e76ee3a2)
    cover a converged miss at 14.8684 against 14.3371 and the missing
    fit case. Rescoring the retained trials still yields 71 of 100.
- [x] Check the fit inputs after decoding (ff-wp-05-5uf.60).
  - [x] Reproduce six failures at `8049786b` with the new tests alone.
  - [x] Require unambiguous conditions and chronological visits. Validate exact
    exposure against status, censoring and REMPER before filtering either roster.
  - [x] Compare tied stems in reversed order, including mixed measurement heights.
  - [x] Check the standard growth suite at `faa25fc2` including 12 crossing tests.
  - [x] Check 10,000 roll-forward worlds (812,160 rows and three planted
    faults), then 1,000 matched stands and seven 500-stand mismatch panels
    with the assumed measurement fixture at `7a18c4c1`.
  - [x] Check all five recovery arms in release mode. Keep the missing owner
    measurements explicit.
    [Crossing and simulation replay](../docs/delivery/artifacts/83a24cc80009e21acf2af937d83bec6411b4fd3c649cbc1353a013836096f984)
- [x] Check the returned coefficients at the iteration limit (ff-wp-05-5uf.61).
  - [x] Reproduce the previous score and likelihood after the last accepted
    update on both growth laws and mortality. All three tests failed with a
    single allowed iteration on the previous implementation.
  - [x] Replay the fits across 16 budgets, including short traces and zero-budget
    refusal. Compare the reported values with fresh likelihood evaluations.
  - [x] Check a shortened Newton step, cancellation, covariance and recovery.
    The standard suite at `9d362853` passed 535 tests with four opt-in cases.
  - [x] Repeat the full 500 fits on the updated solver and retain the measured
    arm totals and negative control. The completed run at 9b04ba25 supersedes
    the unsuccessful wrappers. Main, zero, low and height recovered 94, 100,
    91 and 96 per 100. Low replicate 46 failed to converge. The mortality
    sensitivity count was 71. See the [test summary](../docs/delivery/artifacts/2dd2a34a31f2fadeb796a5ca0934e951ff6cc989872507fb329d585f204ba090)
    and [500 retained trials](../docs/delivery/artifacts/dfd3a9699470c7b215eec16961e4d24eb69abb35d7e9bc0693a43c1fbb214ead).
    Run `python3 -BI e2e/wp05_replay.py` to check these offline.
- [x] Run the original fit and recovery probes on RCH (ff-wp-05-5uf.62).
  - [x] Keep all 11 fit steps. Check roster variance, survival and CR1 against
    the known answers. Exercise the production refusals and test-only foil.
  - [x] Recompute the recovery rule and coefficient totals from each of 25
    replicate rows. Keep the mortality arm diagnostic separate.
  - [x] Register one run slot in a temporary worker directory, refuse a
    duplicate and recheck the committed registries without filing a gate.
  - [x] Test malformed responses and incomplete runs. Keep the two ordered logs.
    [Fit and recovery logs](../docs/delivery/artifacts/b3f1e36327d8c3bcdcdeb863909d6898b118ee0bebaf5f1156d7d319181a8863)
    include all 11 fit and 7 recovery steps on five remote jobs. The duplicate
    slot returned refusal 240. All 13 host tests passed. Registry inspection
    found 16 pending gates. The temporary slot carries no approval.
- [x] Check recovery evidence against every replicate (ff-wp-05-5uf.63).
  - [x] Try missing, repeated and mislabelled rows, a missing foil and an edited
    statistic. Try a stale pass after an honest 89 of 100 failure.
  - [x] Recompute the counts and check the five arms, receipt identities, full
    thresholds and unscored mortality control before emitting measurements.
  - [x] Preserve the three-replicate diagnostic and verify an honest failed run.
    [Evidence checks](../docs/delivery/artifacts/a253302806bf2cbddf78578990ea642dd5f7f46b4192f34d88592c13e46f4e10)
    cover six prior failures, 541 standard passes, seven focused passes and Clippy.
- [x] Verify interval-censored mortality probabilities (ff-wp-05-5uf.64).
  - [x] Reconcile the probability and log-likelihood readers at tiny hazards
    and short exact intervals. Check score and curvature against calculus.
  - [x] Test zero exposure, rare annual events and wide exposure ranges.
  - [x] Refuse invalid public designs and missing-status count overflow.
  - [x] Recheck the five-stem crossing, recovery tests and all targets.
    [The interval checks](../docs/delivery/artifacts/45d96d20fb49980cca917b813d1c2fd4072ed0e987954ab0d74689c1611bf1d8) cover
    eight prior failures, 549 passes with four opt-in cases and release replay.
- [x] Freeze the study population at the previous visit (ff-wp-05-5uf.65).
  - [x] Change forest type and origin after a harvest. Verify that membership
    and all held ancestors stay frozen and that the outcome still changes.
  - [x] Retain deaths and removals. Exclude a newly established plantation
    and require both eligibility codes on the same baseline condition.
  - [x] Recheck all three golden files, the ingestion suite and Clippy.
    [Four reproduced failures and 486 passing tests](../docs/delivery/artifacts/d1ea547bc1a22c4cd779d041fbfde44cf828d6817b9aed31a7bd1d51ef7664d7)
    include two earlier visits from a harvested holdout lineage.
- [x] Build the previous-visit M-FIA design (ff-wp-05-5uf.66).
  - [x] Validate the evaluation dates and holdout against the training corpus
    before using any previous conditions. Keep this join in memory.
  - [x] Group current condition splits by previous condition. Use the actual
    sampled share for each stem. Check all-species BA, PBAL and RELHT.
  - [x] Track missing status and candidate exclusions, known zeros, measured
    heights, site trees and the full initial diameter range for loblolly.
  - [x] Recheck links, roster order, publication cuts and stale inputs on
    the typed fixture. Check both Cargo closures with the unchanged wire format.
    [Results](../docs/delivery/artifacts/b3ebeae66d832cb53293d06c8b67e7d0ced06cf42d62e97ed7c828ff6f1d93d5)
    include 715 core, 491 ingest and 560 growth passes. The previous visit
    stays in memory. Real use requires an approved way to supply those inputs.
- [x] Fit height and ingrowth on M-FIA inputs (ff-wp-05-5uf.67).
  - [x] Assign five folds with the county hash. Test paired county standard
    errors, fixed tie order, unequal county sizes and 29 versus 30 stems.
  - [x] Fit Wykoff on both height sources. Check the predicted change from
    one diameter to another against a known curve.
  - [x] Fit Poisson counts through the full seven-term path. Keep the exposure
    offset, median new-tree diameter, density per subplot tree and CR1.
  - [x] Check predictions held out by county, rank failures, missing support,
    cancellation and solver budgets. [Results](../docs/delivery/artifacts/1f65595d1badc492d5d799bd371eb42e33e6462f8f94db3bffbd292832a87cb6)
    include the reversed 160-plot replay and all 569 standard growth tests.
- [x] Fit M-FIA mortality under independent censoring (ff-wp-05-5uf.68).
  - [x] Use all 12 candidates on one stem roster, with a county fold per
    tree and a separate model selection path from the ingrowth counts.
  - [x] Reuse the checked interval, removal and survivor contributions.
    Compare each held-out likelihood with a separate calculation.
  - [x] Recover the planted diameter and competition terms in 40 counties.
    Check CR1, empty support, cancellation and budget exhaustion.
    [All 24 focused tests passed](../docs/delivery/artifacts/dae14b53a65cd315695b8c42a4e1c69b8a791ef2fe5012daaadba2959e3f9cbb).
    The synthetic fit selected both planted terms and an extra crown term.
    Mean absolute annual probability error was 0.00911 on 1,920 held stems.
- [x] Fit M-FIA survivor diameter growth (ff-wp-05-5uf.69).
  - [x] Require the measurement scale and fixed bark ratio with their sources.
    Retain the initial diameter range, all increments and 0.1 inch resolution.
  - [x] Recheck the inside-bark endpoint at partial periods. Check both
    derivatives of the marginal likelihood and the bounds of all 48 nodes.
  - [x] Select on five county folds, keeping all 12 candidates and the paired
    one-SE rule. Check CR1, convergence, work limits and refusal paths.
  - [x] Run the full synthetic recovery test with separate growth and
    mortality selections. Keep actual FIA qualification separate.
    [All 60 single-term folds](../docs/delivery/artifacts/cf96dc15475bd06b6ac0cc8cd16ac548f9f3bb369626ce3feae5f711f5289d95) passed after the Newton
    step correction. A saddle in log SD had stalled one fold. The refit
    retained 36 nonpositive increments among 859 synthetic survivors.
- [x] Bind provisional M-FIA candidates to the frozen cut (ff-wp-05-5uf.70).
  - [x] Check raw snapshot and full evaluation hashes independently against
    the synthetic ingestion corpus. Preserve evaluation types in the digest
    and expose the state and EVALID pairs used for overlap.
  - [x] Refuse a stale receipt, wrong manifest, nonconvergence and shared
    ancestry. Check the provisional ID with absent inflation and sorted
    distinct training lineages.
  - [x] Run integration tests and recheck the shared skill and contrast paths.
    [Training and split checks](../docs/delivery/artifacts/67da3bbc58bb33112df45f29f875cedfccc3d616f5d1beb6ce944845aedb4727)
    passed on the synthetic corpus. Live training remains unapproved.
- [x] Check county covariance inputs (ff-wp-05-5uf.71).
  - [x] Reproduce overflow and invalid row shapes in the public reader,
    sandwich, standard error, submatrix and Wald calculations.
  - [x] Validate dimensions before allocation or indexing. Check the full
    covariance before computing a statistic or binding a card.
  - [x] Exercise the joint two-parameter example and malformed inputs with
    and without optimizations. Recheck receipt and recovery callers.
    [Eight controls](../docs/delivery/artifacts/9d5c092aff6b9c85ba87e598f441fbc99b50a8ba393c2222b69d2a2de817f197)
    passed in both profiles. Seven failed on the earlier reader, including
    two dimension overflows and two indexing panics.
- [x] Identify the four M-FIA equations by their form (ff-wp-05-5uf.72).
  - [x] Bind the link, offset, term order, ecological coding and period law.
    Keep the forced Wykoff design and the condition-only ingrowth design.
  - [x] Check against an independent digest. Reject wrong axes, bad coding
    and a supplied fit whose form or parameter count differs.
  - [x] Exercise the candidate calculation on the original frozen split.
    [Form checks](../docs/delivery/artifacts/d41a70c993f3356940c59ac8ed6a48a3e30f440255855d0fe4866ba8740bda7e) cover all four ordered blocks.
- [x] Estimate a joint covariance across the four axes (ff-wp-05-5uf.73).
  - [x] Align county scores from the final refits. Retain the effects of
    shared counties and use the union of the four observation rosters.
  - [x] Compare the result with a hand calculation in original units.
    Check an absent county, off-diagonal terms and the log SD position.
  - [x] Fit all four equations using one work budget. Test cancellation,
    missing protocol, exhausted work and the complete synthetic panel.
    [The 19 by 19 matrix](../docs/delivery/artifacts/c9c4c98bdd23cbe27d0c05c9b3607b8af8ad318509b601aeb220aae9095f150e) retains the diameter and
    mortality intercept covariance of 0.0098688 in this panel.
- [x] Verify the §14.4 calibration record (ff-wp-05-5uf.74).
  - [x] Preserve the existing inline diagnostics. Bind the selected paths,
    exclusions, sources, diameter range, entrant diameter and frozen split.
  - [x] Compute digests for CV, parameters and CR1 from canonical bytes.
    Check support counts before conversion and reject mixed records.
  - [x] Recompute the provisional ID and replay the three referenced
    documents on the synthetic panel. Refuse edited records and ancestry.
    [The release and independent replay](../docs/delivery/artifacts/59b74ca605b00de176fb838ee70c86b80144ded6909204a761ea86ffc6715a71) checked
    34 selection steps and 1,920 training lineages. Mortality included
    an extra log crown effect. This is a synthetic provisional fit.
- [x] Remove reverse imports in the shared model identity (ff-wp-05-5uf.76).
  - [x] Locate the layer refusal on `93ccc96b`. Keep the prescribed K1
    inventory-to-growth direction and preserve both public API paths.
  - [x] Recheck invalid scales, null and zero, lineage ordering, the frozen
    split, and byte equality of all four retained calibration documents.
  - [x] Rerun the entire growth suite, Clippy and 18 static checks.
    [The refusal and verification](../docs/delivery/artifacts/c294c1f03dcd66ba182552a2a5b61b6de4420136da03c890eeb9dca695067b19)
    include 605 passes, seven ignored tests and two opt-in release passes.
    All four canonical documents reproduced byte for byte at `100b21ab`.
- [x] Exercise the selected M-FIA equations together (ff-wp-05-5uf.77).
  - [x] Reuse the training competition calculation. Check the full opening
    condition, including other species, equal diameters and partial groups.
  - [x] Apply the five-year law to one through five years. Check the
    boundary for ingrowth, mortality exponent and inside-bark increments.
  - [x] Check neutral axes and invalid input. Compare the results with
    independent calculations on the fitted synthetic panel and retain
    the output. Keep real calibration and card admission separate.
    [The verification](../docs/delivery/artifacts/bf4ddccb19f363ad6c99c185c2d50e73fe97851dee76c4adac95314051338abb)
    covers 75 numerical comparisons and 14 neutral axes. The committed
    growth suite at `f81bcf17` passed 607 tests and ignored seven.
- [x] Audit mortality selection on new panels (ff-wp-05-5uf.78).
  - [x] Fix the design before drawing the panels. Use Philox kernel 1001,
    seeds 78000–78099 for training and 79000–79099 for evaluation, with
    40 counties of 48 stems per set. Use disjoint county labels. Repeat
    tile 23 of the synthetic mortality generator and tile 24 for the
    0.12-inch normal opening error, rounded to tenths. Score against
    the five-year risk at the unrounded, error-free diameter.
  - [x] Pair three cases by reusing the same draws. Start with the null
    crown effect. Then add −0.55 × ln(crown fraction / 0.5) to log hazard.
    Finally replace that term with a county intercept from tile 25,
    normal with SD 0.65 and mean −0.65²/2. Keep independent censoring.
  - [x] Compare the existing paired one-SE choice with a fixed model
    containing diameter squared and basal area in larger trees. Preserve
    the entire path, coefficients, clustered SEs and named failures.
    Count selection, including extras and crown intervals excluding zero
    using ±1.96 SE. This is diagnostic after selection.
  - [x] Independently regenerate held risks. Report bias, excess expected
    Brier score (mean squared risk error), and calibration by predicted
    probability fifths of width 0.2. Count paired wins and ties. Keep all
    seeds, failed fits and assumptions visible. No model tuning.
  - [x] [Reproduce the 300 panels](../docs/delivery/artifacts/b0003e7dbc29dfa101c73ce70e69c0648c97b6c86f748c23b79cf8f732dd45bc)
    and all 118,500 candidate-fold fits. Crown improves every paired
    evaluation when planted. With a hidden county effect, three of 100
    fits select it with an interval excluding zero despite no true effect.
- [x] Validate the whole stand with pending recruits (ff-wp-05-5uf.79).
  - [x] Trace the post-step check and the rebuild order. Include weights
    of newly staged trees, while preserving the established cohort age.
  - [x] Compare three failing paths at the original revision. Check
    diameter, basal area, density, malformed columns and ID collisions.
  - [x] Verify rollback and exact agreement on a closed boundary after
    the real slab rebuild. Repeat the growth tests and Clippy.
  - [x] [Retain the three failures](../docs/delivery/artifacts/dd9d7dc66e9e36abd84862eb2534e7b2f8b3c6b5b97f46e30a758c3ccfd16ebd)
    and the integrated results. At `721bc3c7` all 611 active tests passed,
    eight were ignored and Clippy passed on all growth targets.
- [x] Carry units through M-FIA prediction (ff-wp-05-5uf.80).
  - [x] Trace the real-tree claims failure at `46b78f0d` to 11 parameters.
    Share diameter in inches between inventory and fitting. Distinguish site
    index, elapsed exposure, sampled share and standardized draws. Keep the
    likelihood helpers inside the diameter model and preserve the layer order.
  - [x] Check invalid measurements and zero exposure. Reject mixed units
    at compile time. Compare the original and revised synthetic predictions.
    (2026-12-22/23 on the bead: zero differences before and after, both
    compile-fail doctests among the 12 passing.)
  - [x] Check the growth targets, Clippy, the full xtask library and the
    static checks without edits to the checker or exemptions. Passed
    2026-12-23, then broken on main by the biophysical module's 31 bare
    floats (2026-12-27). Those now take unit types
    (`biophysical/quantities.rs`); on that tree the xtask library passed
    1,209 of 1,209, growth 674 tests, Clippy clean, the showcase's output
    unchanged to the byte. Exemptions untouched (86).
- [x] Record the price evidence behind the Sabine Pine decision (ff-wp-10-o5t.24).
  - [x] Hold the selected publication hashes and verdict fixed and change
    suppression counts, archive status, pending periods and notice identity.
  - [x] Keep exact cell counts and the expected issue order in measurements.
    Preserve zero support and the selected frozen replay without copying prices.
  - [x] Check 81 four-cell tables, including exactly half suppressed.
  - [x] Recheck the price and forest thresholds, fallback and synthetic refusal.
  - [x] Replay all 47 cases from quarantine to the synthetic decision.
    [The retained results](../docs/delivery/artifacts/b3a51926ff70b17d11f543a7322fa1e32cae1e9b455ef4f42799cba55aee53c7)
    cover 303 verifier tests at `a266b18c`, 15 generated scenarios, 27 invalid
    inputs and five changes in transit. No live decision was filed.
- [x] Bind the separate fallback assessment to its supporting data (ff-wp-10-o5t.25).
  - [x] Test altered source evidence for a fixed fallback decision.
  - [x] Preserve exact LA counts, thresholds, query and price support.
  - [x] Include the chosen source set and frozen snapshot in the disposition.
    Check the no-action case and keep the drills separate from live records.
    [All 309 tests passed](../docs/delivery/artifacts/338a766e49dd6eed430fa091623820e93bd61a8553869491756fdc77f9fb91ee)
    at `b09aecd4`. All 47 end-to-end cases matched the prior decision logs
    after removing timestamps. The live data and gate conditions remain open.
- [ ] Retain each result, check the committed tree through RCH and reconcile
  the local branches. Keep live mirror custody, M1 and calibration gates open.

## Connect national forest evidence to the 629 priority areas (ff-wp-03-bmd.34)

- [x] Verify the original selection, the external USB volume, reserve space and
  set up a USB-backed GIS runtime using prebuilt packages.
- [x] Preserve original URLs, bytes, dates and checksums for the five source groups.
  - [x] Record 124 captures (16,003,731,081 bytes). Verify all lengths and
    repeat SHA-256 for the 105 captures up to 10 MB. Keep the company
    transcription separate from downloaded bytes.
- [x] Resolve 623 2024 Census boundary matches. Leave six historical codes unplaced.
- [x] Compute TreeMap 2023 forest composition and structure summaries from
  supported cells. Keep imputed pixels separate from ground measurements.
  - [x] Read 30 m type and height data. Resolve all 143 observed forest type codes.
  - [x] Resume interrupted live volume downloads with verified byte ranges.
    Check ZIP integrity and compute means on each layer's own support.
- [x] Measure LCMS disturbance across the priority areas. Compare removal
  pixels with dated FACTS polygons and keep different treatments separate.
  - [x] Overlay the three annual maps on 288 same-year records. Break out
    commercial thinnings and clearcuts.
- [x] Intersect 3DEP project footprints with the counties and sample actual
  elevation or point data. Distinguish acquisition coverage from measurements.
  - [x] Check 97,379 sample points, then decode nine LiDAR overview nodes.
- [x] Summarize the national ownership model. Check large parcel geometries
  without collecting personal fields. Distinguish reported and modeled uses.
  - [x] Match nationwide PAD-US easements and organized-town parcels in Maine.
    Keep Weyerhaeuser's state totals separate from parcel geometry.
- [x] Connect wood-processing facilities and major roads. Check a public sale
  source. Distinguish candidate destinations from verified mill operations.
  - [x] Extract nine FY 2025 regional reports. Resolve active ECHO candidates.
  - [x] Route on exact shared TIGER vertices. Record both gaps separately
    for 597 routes. Price only the mapped length with explicit user inputs.
- [x] Reuse the native grids and road graph on the 1,357 regional FACTS polygons.
  - [x] Check all 701 overlapping annual measurements for the 288 dated records.
  - [x] Join by activity ID. Keep repeated treatments, dates and gaps visible.
    TreeMap supports 1,355 records, LCMS 1,357 and road segments 1,356.
- [x] Join by exact county code. Keep unsupported values missing, test joins,
  replay the outputs and record exact coverage and limitations.
  - [x] Keep sampling uncertainty alongside FIA estimates. Run ingestion tests.
  - [x] Run 24 ingestion tests and 27 headless browser assertions. Replay both
    maps, both CSVs and the manifest byte for byte. Keep the
    [coverage receipt](../docs/delivery/artifacts/c53141f696a36f2ca1d1f9890d0fa6c59ab34bf549203757c02fded38ccff618).

The USB snapshot lives in `franken_forestry/national`. This screen has no
stand calibration, independent accuracy assessment, title verification,
confirmed mill access or formal mirror admission.

## Find the largest timberland concentrations in the US (ff-wp-03-bmd.32)

- [x] Check active mirror rows, the Sabine landbase, world and end-to-end gates.
- [x] Verify the external USB mount and free space. Keep downloads, temporary
  files, derived tables and maps there. Never create a missing mount directory.
- [x] Inspect the FIA reporting groups. Choose one per state, retaining coastal
  Alaska and the last statewide Texas group instead of double-counting East Texas.
- [x] Preserve the original FIA reports, request URLs, vintages, checksums and
  Census boundaries for offline replay on the USB disk.
- [x] Validate report metadata, identifiers, sampling errors, county and ownership
  subtotals and full totals. Test invalid, missing and mismatched data.
  - [x] Distinguish zero-plot padding from a measured zero. Include flow-only
    observations and keep unavailable ownership distinct from private ownership.
  - [x] Retry the timed-out national flow request in disjoint regions. Growth
    covers 2,648 areas and removals 2,041. Both Wyoming requests returned HTML errors.
- [x] Join the estimates to county boundaries. Count historical codes separately,
  show uncertainty and leave absent estimates blank.
- [x] Check both Sabine jurisdictions, run 12 reader tests and 12 browser assertions.
- [x] [Replay the export](../docs/delivery/artifacts/f48333e7ad2511dce8de12f0e62da3380b28199969b2732f24e8a0b6d4dd82ab) and close the bead.
  On the USB disk, open `franken_forestry/us-timberland/atlas/index.html`.
  Of 2,740 areas with acreage, 2,726 match a 2024 Census county code. No stand
  or property inventory is implied. The formal mirror and BD-131 remain open.

## Locate reported public harvest activity in the pilot region (ff-wp-03-bmd.33)

- [x] Query USFS FACTS for the 2011–2020 and 2021–current layers over the same
  East Texas / western Louisiana window. Preserve both publisher ID sets.
- [x] Check for missing features, duplicate activities, dates, units and geometry.
- [x] Show completed activities by fiscal year and district. Keep plans separate.
- [x] [Verify the timeline](../docs/delivery/artifacts/cc8c17fb8b14bf5776139fc89ff22f65040342ee27a06b5f60eb7bf64a4f260c) and run eight browser assertions.
  Both publisher ID sets matched, with 746 and 611 activities. Overlapping polygons
  and repeated treatments cannot establish unique acres or private harvests.

## Verify the forest data behind the Sabine Pine decision

- [x] Check both ready queues, CASS, recent commits and the live build queue.
  Trace BD-331 from the pair counter through the price check and fallback.
- [x] **ff-wp-10-o5t.22** [Check county support](../docs/delivery/artifacts/081f3eeeedd93ee2de4cfabfa416a7f69a41436793093d662a73a209d62992a8) before applying the thresholds.
  - [x] Reproduce the false pass. RCH job `30160879672623640` accepted 19 listed
    counties for a claimed 20 on `be3cf02b` with the regression tests.
  - [x] Reconcile each count with unique, sorted FIPS and plausible pair totals in `671adfdb`.
  - [x] Check East Texas membership and the remaining statewide pairs.
  - [x] Test empty support, real counter output and both threshold boundaries.
- [x] **ff-wp-10-o5t.23** [Bind the forest input](../docs/delivery/artifacts/a0bb1a4f1e56003c4afea0842ca56bc48d22968071285821e11f3dd37f8bcd3e) to the decision.
  - [x] Test absent, competing and substituted snapshots and a changed digest.
  - [x] Bind the FIADB sources to the release and volume edition. The same
    pre-fix run passed without any state pins. Changing a state digest left
    the recorded measurements unchanged.
  - [x] Preserve the pending and synthetic paths and the price-only checks.
  - [x] Keep measurements counts-only and distinguish different checked inputs.
- [x] **ff-wp-03-bmd.31** [Connect the SQLite result](../docs/delivery/artifacts/e9c6f24172ba3dd1b8df19a8b03b07c4f728dc2f43d7e5afbb664c09a75480d9) to the Rust county check.
  - [x] Return sorted supported FIPS only on request. Verify the default growth SQL
    matches `be3cf02b` byte for byte. Reproduce both report fixtures in `671adfdb`.
  - [x] Test duplicate conditions, absent intervals, exact thresholds, no visits, and West Louisiana.
  - [x] Compare the standalone and captured ZIP paths. All 23 FIADB Python tests
    passed. Check document and plot identifiers stay out.
  - [x] Import the pinned report into the verifier. Refuse altered bytes, wrong selections,
    wrong states and impossible counts. Replay actual output from generated state databases.
- [x] Compare the 72 generated reports with the expected counties and pair counts
  derived directly from visit indices. Both input orders matched for both states.
- [x] Replay the original 40 wedge packets on `671adfdb`. RCH job
  `30160879672623664` returned byte-identical responses, including provenance.
- [x] Run the full Python suite under `tests/`. All 400 tests passed, including
  the 15 wedge tests and their 62 seeded defects.
- [x] Document the opt-in output and evidence requirements in `b2ab1e4f`.
- [x] Compile the verifier tests through RCH. Three direct test requests timed
  out in the queue. Build `30160879672623705` produced the test executables.
- [x] Run the hash-checked verifier library tests through RCH. Job `30160879672623848`
  passed all 252, with zero ignored or filtered out.
- [x] Retain separate evidence for each closure. No live BD-331 decision was made.
- [x] Recheck all closures, the 18 repository checks and Git. RCH job
  `30160879672623858` verified `ff2336d4` with zero tracked differences.
  All 18 checks and all 279 closure records passed. Both queues returned
  zero ready items. There were no active dependency cycles.

## Run the PDF converter inside the mirror

- [x] Recheck both queues, recent work and local and remote branch tips. Trace the
  Southern and presale paths to the extractor interface. Only tests implement it.
- [x] **ff-wp-03-bmd.30** Share one converter pin check across both price and presale.
  - [x] Demonstrate the wrong-tool and runtime pin and UID failures on the old presale path.
    RCH job `30160879672623110` on `f4d95b7d` with the regression test accepted
    all three cases instead of refusing 526, 526 and 330.
  - [x] Propagate 526 and 330. Keep ordinary conversion failures nonqualifying.
  - [x] Check WA and BCTS snapshot and layout digests, species headers and
    [damaged packages](../docs/delivery/artifacts/a5cbd73adc4721b05d8035784d838a87ce9c0ea34259f0cf0a6754745a2f47c7).
- [x] **ff-wp-03-bmd.29** Connect the mirror to the installed converter.
  - [x] Check the effective UID before opening the tool. Verify its name, binary
    digest and exact version and recheck the executable for each conversion.
  - [x] Bound input, output and runtime. Keep document bytes and diagnostic text
    off the command line and out of files and logs in `831ea275`.
  - [x] Test failed, stalled and oversized conversions, including partial output.
  - [x] Feed [81 generated PDFs](../docs/delivery/artifacts/7f093e39f45612cd51f486597ac5ca29e1a989512adf5c285c3b47e0a1594162)
    through admission and the TTPT cell counter. Compare layouts, both digests,
    cell counts and half-share boundaries. All 57 targeted tests passed with
    Poppler 26.01.0 on RCH job `30160879672623148`.
- [x] Document how to supply the production pin and exercise the host tests.
- [x] RCH job `30160879672623153` passed 430 ingest tests. The three opt-in
  Poppler tests passed separately. The cross-account custody test was ignored.
- [x] Verify the repository checks, Beads and Git after both closures.
  - [x] Declare both internal ingest changes in Beads after `check-artifacts`
    flagged the missing labels. Neither introduces a project format, registry or binary.
  - [x] RCH job `30160879672623179` passed 18 of 18 checks at `d9c5a65c`
    with zero tracked differences and 276 of 276 closure records verified.
  - [x] Recheck the queue. Both br and bv found zero ready items and br found
    no active dependency cycles.

  The fixture tool is not an approved publisher pin or a live data admission.

## Count Southern price evidence without dropping suppressed cells

- [x] Recheck the merged main tree, recent sessions, Agent Mail and Beads. Both
  ready queues were empty. Trace BD-103 from the capture map to the wedge count.
- [x] **ff-wp-03-bmd.27** Bind each selected price issue to its manifest before extraction.
  - [x] Reproduce the bad URL, terms, competing PDF and dropped column on `e1616fd4`
    with the new regression tests. All four failed on RCH job `30160500071334061`.
  - [x] Test competing PDFs, exact retries, missing issues and mismatched capture pins.
  - [x] Keep the first publication canonical in either order. Reject ambiguous inputs in `8a9229ae`.
  - [x] Preserve the terms URL, hold a changed digest and keep LDAF validation-only.
  - [x] Retain the [11 capture checks](../docs/delivery/artifacts/4d9e2c318de1c475fc2ede58187ef7f230b836aa61838efc8f16f4aba00d50fe)
    separately from the cell counts. RCH job `30160500071334144` caught the
    duplicate close reason on the first pass.
- [x] **ff-wp-03-bmd.28** Count TTPT stumpage quantity cells on a reviewed issue.
  - [x] Prove a missing, renamed or repeated column cannot silently change the denominator.
  - [x] Bind dialect, source, token provenance, input limits and custody digests in `8a9229ae`.
  - [x] Run local `pdftotext -layout` on all 81 generated four-cell PDF tables.
    After the trailing line and page breaks all 81 matched. 48 were below half,
    24 exactly at half and nine above it. The Rust test uses a separate fixture extractor.
  - [x] Bind expected product and region observations, exclude delivered prices, and
    check missing, repeated and substituted rows, including at exactly half redacted.
  - [x] Compare the aggregate with independently counted tables. Keep custody data local.
  - [x] Retain the [ingest tests and PDF comparisons](../docs/delivery/artifacts/76dc7207b45cbbc4b6e3bacb66c76ce6506709302f45858716e97b3deaa23f5b).
    RCH job `30160500071334091` passed 427 tests including all 26 Southern price
    tests. The cross-account custody test was ignored.
- [x] **ff-wp-10-o5t.21** Bind the wedge price decision to the snapshots it reports.
  - [x] Require one checked TTPT pin per observation or suspension in `576c21f6`.
  - [x] Recheck the previous responses against the independent expectations. All 15
    Python wedge tests passed. Keep both orders of 20 packets for the Rust comparison.
  - [x] Check ordered scope digests, missing and extra pins, pending positions, wrong
    publishers, changed notices and the existing decision matrix.
  - [x] Recheck the synthetic path, including both positions pending and a mirrored notice.
    All 40 responses from RCH job `30160500071334154` matched the prior run byte for byte.
  - [x] Retain the [replay and verifier tests](../docs/delivery/artifacts/0f436a6d7a57103dcd9ff70f447c99f994922426713c27969373d1aee5f8ecc3).
    Job `30160500071334244` passed all 33 wedge and 18 kill-switch tests, with
    194 other tests filtered out. The earlier build alone did not run those tests.
- [x] Rerun all 18 static checks after separating the two ingest closures.
  RCH job `30160500071334188` passed all checks on `ebed6a41` and verified 273 closures.
- [x] Recheck the tracker and repository after the verifier closure.
  RCH job `30160500071334341` passed all 18 checks on `493dd07d`, including
  274 of 274 closure records. No active dependency cycles or ready items remained.
  Registry activation, live capture, price calibration and BD-331 remain separate.

## Measure the effect of the growth criteria on Sabine Pine support

- [x] Check the tracker, peer activity, recent changes, provisional query and the
  B3D-WP-10-41 predicate. The rehearsal takes only generated conditions.
- [x] **ff-wp-10-o5t.20** Test whether one invalid visit can supply the 200th pair.
  - [x] Reproduce self-links, inconsistent geography and text masquerading as an interval.
  - [x] Reject invalid counties and self-links and require consistent county membership
    across distinct qualifying visits. Test both orders, exact repeats and excluded rows.
  - [x] Fix the zero-interval regression caught in the first full run. Restore the eight
    columns consumed by Rust quarantine and refuse self-links there too. 15/15 Python
    wedge tests passed after the repair in `89367370`.
  - [x] Compare the Rust counter with the rehearsal on 64 inputs (see .25 below).
  - [x] [Replay the Rust quarantine and decision](../docs/delivery/artifacts/0293ea32370b38643d7221cb3f4228ff88a8c8be8102a66f4229c089ea780069)
    on `9632e5a6`. The 15 decisions and 32 refusals matched. The independent check
    of that output also matched 15 SQLite histograms and caught all 62 seeded errors.
    The Rust ingest and quarantine filters passed 36/36 on `89367370`.
- [x] **ff-wp-03-bmd.25** Run the growth predicate on a supplied SQLite member.
  - [x] Pin state, member, EXPGROW, release, edition and county roster together.
  - [x] Refuse one population key assigned to two evaluations. Before the repair this
    substitution still reported 20 counties with 200 pairs.
  - [x] Reuse the provisional join, check the evaluation type, and measure the difference
    after requiring a positive remeasurement interval.
  - [x] Report TX totals and shortfalls, East TX or West LA subtotals and digests.
    Check for disclosure on success and refusal. Do not set a Louisiana threshold.
  - [x] Exercise the public command, incorrect pins, duplicates, membership and numeric boundaries.
    All 17 FIADB query and command tests and 11 rehearsal tests passed.
  - [x] Check 100,200 generated visits by enumeration. The added rows restored the
    twentieth county. 90,188 pairs qualified including 65,148 in the selected region.
  - [x] [Reproduce the growth comparison](../docs/delivery/artifacts/fd111b28d98b313421c4b6dcf9d762aef89d8251ef0814edadb17c5f78571710).
    The SQLite command, rehearsal and Rust counter agreed on 56 generated counts and
    eight refusals. The corrected rehearsal regenerated identical comparison bytes.
- [x] **ff-wp-03-bmd.26** Measure a captured public state archive in ingest.
  - [x] Verify the handoff, state, release, status, receipt, terms and archive pins.
  - [x] Read one size-bounded database into private scratch without trusting archive paths.
  - [x] Exercise an actual capture and handoff on loopback. Compare with the standalone
    command and test damaged, ambiguous, protected and pending inputs.
  - [x] Verify that the store is unchanged, scratch is empty and no private keys leave ingest.
  - [x] Document the archive command and [retain its checks](../docs/delivery/artifacts/8263b930876cdd18a55f9f965205a155d38db2f9fb36a1a8ecf6afc599cfa7c1).
    All five archive tests and 17 standalone tests passed on `0da8f31a`. The first pass
    derives a member digest even when the caller has only the reviewed handoff.
- [x] Rerun Python discovery on `0da8f31a` (399 passed). Confirm three closures,
  zero ready items and zero active dependency cycles.
- [x] Run the Rust verifier's `gates::wedge01` tests with `t-layer` on Linux.
  RCH job `30160500071333899` on `f16a5ea1` passed all 31 selected tests, including
  the invalid last pair. There were 212 unrelated tests filtered out. The verifier
  sources are unchanged through `9ace5445`. No live wedge decision was made.
- [x] Verify the three retained BLAKE3 digests and run the 18 static checks.
  RCH job `30160500071333934` on `9ace5445` passed all 18 with zero tracked differences.
  All 271 closed rows passed, with 644 other rows outside the closure check.

## Keep binary cells out of FIADB counts (ff-wp-03-bmd.24)

- [x] Replace one field at a time with a BLOB. On `14a78f5a`, each of the five substitutions
  still reported 20 counties and 200 visits despite the Rust reader rejecting binary codes.
- [x] Check the storage class before converting evaluation, state and year values in `79933b79`.
- [x] Test the five mutations in SQL and the command. All ten failed before the fix.
  [12 command and query tests](../docs/delivery/artifacts/d8b345271d75eb3bcc2a8a3b47290bdf9f323034e11b2409b8e8bbc897b5d2a8) passed after it.
- [x] Replay text, integer and binary inputs against the Rust reader on RCH 30158497307956781.
  All 19 counts and 36 refusals matched. These were generated inputs.
- [x] Recheck the README example and close the task with the retained replay. Zero ready after close.

## Count consistent FIADB remeasurements before assessing Sabine Pine (ff-wp-03-bmd.22)

- [x] Check the ready queue, Week-1 prerequisites, existing query and §14 boundary.
- [x] Reproduce on `1a516de1`. One conflicting copy turned 19 counties and 200 visits
  into 20 and 200. Removing another county value still returned 20 and 200.
- [x] Check one evaluation and matching state per input before writing results.
- [x] Count both totals from the same visits. Require a valid county and reject
  conflicts in predecessor, year or county, including reversed input order.
- [x] Keep the provisional predicate distinct from the final §14 test. Share the SQL
  between the Rust log and the SQLite command.
- [x] Test both sides of 20 and 200, exact repeats, scope exclusions and missing evidence.
  Four SQLite tests passed. All 80 generated datasets matched a separate count of
  6,330 eligible visits among 80,000, including duplicate conditions and assignments.
- [x] Compare the Rust and SQLite results. [RCH 30158497307956734](../docs/delivery/artifacts/bb4e3394754a3af2978080a25ea2baca2c3b750db5b19f7d749b2f232611084e)
  matched 45/45 synthetic inputs with 32 required refusals on the code in `7bed0a3e`.
  No live measurements or final §14 pair counts. The separate Rust test request timed out before admission.

## Measure a supplied FIADB SQLite file (ff-wp-03-bmd.23)

- [x] Execute the shared query with pinned SQLite and snapshot bytes in read-only mode.
  - [x] Check evaluation selection, state, schema, conflicting identities and sidecars.
  - [x] Restrict output to aggregates, predicate digest and provenance. Keep paths and keys private.
- [x] Test public command successes, altered pins, malformed data, deterministic replay,
  empty eligible sets, county and pair thresholds and the refusal channel.
- [x] Document the limits and run the [README command](../README.md#how-many-planted-loblolly-visits-are-in-one-fiadb-evaluation).
  [Ten tests and 14 state checks](../docs/delivery/artifacts/4e8d6089d58a7a1cd4111a8c8ca0f145401f0ef507456951299798b80f81d3d4)
  passed on `14a78f5a`. The state checks used generated inputs only.
- [x] Close both tasks and recheck the ready queue. BD-099, BD-179 and BD-331 still need live evidence.
- [x] Run Python discovery under `tests`. 388/388 passed on the revised code in `79933b79`.
- [x] Compile `fforest-ingest` including tests. RCH 30158497307956790 passed `cargo check --lib --tests`.
- [x] Correct the missing declarations flagged by `check-artifacts` on `48afbfdc`.
  The source changes add no Appendix H formats, project binaries or registries.
- [x] Recheck `85b38e97` on RCH 30158497307956814 with zero tracked differences.
  All 18 checks passed, including 268/268 closure records. No ready Beads or dependency cycles.
- [x] RCH 30160500071333889 ran the separate `fforest-ingest --lib sources::fiadb` Rust tests
  on `3e89f778` after the earlier timeout and disk refusal. All 35 passed with 384 filtered.

## Replan after a mill changes intake (ff-wp-06-fyq.52)

- [x] Check ready work, peer activity, repository history and the actual shift interfaces.
- [x] Reproduce on South80. Replacing Ridge's four slots with zero in the original sheet
  invalidates the November 28 decision before the operator can reroute on November 30.
- [x] Keep the first intake and read optional dated, complete remaining offers by mill.
  - [x] Validate sale, date, reference, units, grades, slot counts and unique revisions.
  - [x] Apply same-day accepted tickets and rejected trips using the old offer.
  - [x] Refuse earlier overuse even if later capacity returns. Charge transit against today's offer.
  - [x] Reconstruct notices as of each issued decision. Reject edits to historical evidence.
- [x] Route through cash, credit, collection, delayed payments, financing and change limits.
  - [x] Show the offer and remaining intake in reports and identify it on crew exports.
  - [x] Keep ordinary reports unchanged and prevent dispatch that ignores the notices.
- [x] Test closures, partial limits, added capacity, reopening, malformed inputs, transit,
  rejections, locks, changes in grade and exact cash limits on the public command.
- [x] Compare with separately reduced sheets, document the example and retain results.
  [Nine public CLI tests](../docs/delivery/artifacts/28b84173ce730e9f67d7e96974b94ee6f870d7f7ee6efe8f45f15b8dd65d21a5)
  passed on `52dec276`. Independent pricing covered 19,683 choices at ten change limits
  and three adjacent cash budgets. Closed the bead and claimed the newly ready .53.

## Recover a shift with the fewest crew changes (ff-wp-06-fyq.53)

- [x] Measure the least feasible change limit and the least reaching a requested contribution.
  - [x] Preserve the current decision, return reserve, active instructions and transit exclusions.
  - [x] Reuse cash and dated financing with buyer delays, debt service, deadlines and payouts.
  - [x] Give the best plan one change below each minimum and explain unreachable targets.
  - [x] Keep conditional alternatives out of crew exports and actual decision replay.
- [x] Exercise zero, positive and impossible targets, revised instructions and rejection.
  - [x] Compare small cases at every change limit and challenge exact cent boundaries.
  - [x] Replay recommended limits on the command line. Confirm original exit codes.
- [x] Document operating limits, retain evidence and reconcile Beads.
  [The independent check](../docs/delivery/artifacts/bdc6a176a6ebb7a9892290b76062d4663064ed5f7043b3164c619b404b0d0ea1)
  matched all 40 limits and 24 target queries in four scenarios on `d3b7563a`. The 16 focused tests passed.
- [x] Run the repository Python suite. All 376 tests passed on `d3b7563a`.
  - [x] Compare 12 ordinary commands against `d17c81bf`. Output, errors and exit codes matched.
  - [x] Replay both README examples and test simultaneous changes at all three mills after
    a second dispatch. Both thresholds matched ten direct runs in each of five scenarios.
- [x] Run the 18 static checks after both closes. The initial run lacked Git history.
  RCH job `30158497307956637` used a verified Git bundle at `98bdad0a`, found zero tracked
  differences and passed 18/18 checks. All 265 closed rows passed. The 644 open rows were unchecked.

## Finish an interrupted Week-1 capture (ff-bd-115-btm)

- [x] Reproduce the loss on `aca3e40d`. Stop after status 2 of 3, let the publisher withdraw
  release 2, then show why an ordinary retry refuses and a full refresh leaves the release pending.
- [x] Save the prepared status and receipt together in private custody. On `--resume`, check the
  original inputs, earlier records and raw objects before publishing or fetching.
  - [x] Preserve the retrieval interval, older observations, held bodies and original retry subset.
  - [x] Stop both exports on an unfinished refresh even when earlier receipts still verify.
  - [x] Exercise repeat interruption, changed terms, redaction, damaged evidence and consumer holds.
- [x] Retain [the reproduction and replay script](../docs/delivery/artifacts/b12942c441c0329bbf111a2382cee8cc25d143504eca2f5f56217db68c9c321a)
  for `3838e8ff`. All 42 interruptions in two manifest orders recovered with exactly 840 requests.
  Week-1 passed 130 tests, repository Python passed 360, capture passed 14 steps and archive passed 11.
- [ ] Live capture still needs the reviewed selection, manifest and terms pins, publisher settings,
  pinned curl and mirror account. The draft consumer map and six missing streams block handoff.

## Find the delivered harvest bid by payment schedule (ff-wp-07-i05.44)

- [x] Check mail, commits, recent sessions, Beads and the status of the registered build host.
- [x] Trace two measured invoices, actual payments, frozen terminal marks and the guarded difference.
- [x] Compare a positive whole-property target against the lower endpoint for every schedule.
  - [x] Retain the offered quote, delivered minimum and one-cent predecessor with paired evidence.
  - [x] Preserve open invoices and distinguish unknown value from an unreachable target.
  - [x] Test zero and positive discount, reversed dates, invalid inputs, minimum and maximum prices.
- [x] Check the thresholds against the original schedule command and independent cash flows on RCH.

## Find one bid covering the whole price and timing grid (ff-wp-07-i05.45)

- [x] Reuse the original cut and the five §19.7 responses, including exact and half-even prices.
  - [x] Compare the proposed bid with every settlement schedule and market assumption.
  - [x] Find the minimum base quote, replay it and show every binding case one cent below.
  - [x] Withhold a common minimum on missing receipts, a zero model price or an exhausted price range.
- [x] Cross-check the grid against the impact command and independent rational rounding.
  RCH job `30158497307954728` matched 200 cases, 6 schedules and 45 market comparisons.
- [x] Run the Rust executable and document the operator example, units and limits. Eight reports
  matched prior hashes. At 394 cents all 15 cases passed. At 393 cents one fell short.
- [x] Retain the [operator checks and Clippy result](../docs/delivery/artifacts/296fd57972efaa4f35e80498a21c9bed02220589fbf94707da94077b313f6c11)
  for `93a4750` and reconcile both Beads. Run the static checks on the resulting commit.
- [x] Run the separate `cargo test -j 2 -p fforest-cli --example episode_value` suite on RCH.
  Job `30160500071333933` on `9632e5a6` completed on `aarch64-apple-darwin` with 64
  passed, zero failed, ignored or filtered. The example sources match `93a4750`.
  The macOS build reported three unused Linux mount helpers in `fforest-ledger`.
  Five requests timed out before compilation. On `d17c81bf` RCH wrapper
  `rchw-c71f01c2-6a60-48c8-afb7-bc19706db025` timed out before admission with no worker assigned.
  On `98bdad0a` job `30158497307956645` stopped at disk admission (RCH-E330, exit 120).
  No other worker was available. Cargo never started. The three example file hashes still
  match the checks on `93a4750`. Clippy with tests and warnings denied passed in job
  `30158497307954808`. The operator checks above ran against the built executable.

## Keep custody evidence after a terms outage (ff-bd-115-btm)

- [x] Claim the raw capture work and check the live selection and mirror role boundary.
- [x] Reproduce an undetected loss after failed terms, a retry and a changed body on loopback.
  On `90e206b` verification, pending retry and forecast export returned 0 with the original missing.
- [x] Preserve distinct unreceipted digests in custody through outages, recovery and ordinary refresh.
  - [x] Carry forward old pending records. Keep these bodies out of receipts, vintage counts and exports.
  - [x] Rehash each referenced custody path. Detect missing, damaged or substituted history before retry.
    At `0ff21f2`, both orders of ten releases retained 18 earlier bodies. Removing them one by one
    produced 144 expected refusals across verification, retry, forecast export and handoff. No requests.
- [x] Retain [the reproduction and regressions](../docs/delivery/artifacts/821211618186baa5b67cec1e5a2befb405777e7b70d05ea68482d3b4db57b75e).
  Week-1 passed 120 tests including 11 pending retry tests. The repository passed 360 tests.
  Capture passed all 14 loopback steps and the forecast archive passed all 11 steps.
- [ ] Live capture awaits the approved manifest, publisher settings and mirror account. Older links
  that no status record identifies cannot be recovered from a raw digest alone.

## Keep rejected loads in custody (ff-wp-06-fyq.50)

- [x] Check mail, CASS, git, Beads and the T05 transit gap against ADR-WOOD-04.
- [x] Trace the saved instructions, remaining intake, load exclusions and crew change limit.
- [x] Validate dated rejections, unique references, slot use, origin, mill, commitments and chronology.
  - [x] Preserve the earlier cutoff and match the first rejection to any outstanding trip.
  - [x] Keep the truck available, exclude only refused destinations and record used appointments.
  - [x] Distinguish a returned hold, new instructions, transit to a different mill and later accepted scale.
- [x] Test repeated refusals, no outlet, contradictory links, changed history and CSV orders.
- [x] Retain command evidence and check the completed custody cases.
  [The 1,813 histories](../docs/delivery/artifacts/46286706783398e23c57c6d87a63e13fcf7a648b824de8cc9f970bcd091f320c) matched twice on `7fba255`. Of 52 valid histories,
  40 kept all orders and 12 exhausted buyer credit. The remaining 1,761 inputs were contradictory.

## Fund the next trip after a refusal (ff-wp-06-fyq.51)

- [x] Attribute incremental trip costs once to the mill, source tract and job.
  - [x] Release transit credit and estimates without inventing an invoice, setup, stumpage or cash.
  - [x] Keep prior costs through redelivery. Check reserves, earnings and the cash floor separately.
- [x] Exercise fresh budgets, borrowing, collection thresholds, return coverage and delay cases.
- [x] Price independent assignments and check the cash threshold one cent either side.
- [x] Run regression tests and compare ordinary reports with the baseline.
- [x] Document the example, retain results and close on verified evidence.
  [All 360 tests](../docs/delivery/artifacts/46286706783398e23c57c6d87a63e13fcf7a648b824de8cc9f970bcd091f320c) passed. Of 262,144 choices, 95,664 fit the mill slots and
  refusal rules. Twelve pairs of cash and net budget decisions matched, as did three collection caps
  under seven payment schedules. Ten ordinary reports were unchanged. Sim only.

## Post corrected mill invoices by date (ff-wp-06-fyq.48)

- [x] Check Agent Mail, CASS, Beads, recent commits and the F11 handoff.
- [x] Trace scale detail, invoice holds, pending payments, open credit and cash through South80.
- [x] Retain original headers and detail. Select only the replacements posted by the cutoff.
  - [x] Require a known mill and invoice, unique reference, posting date, full terms and itemized total.
  - [x] Validate every version and prevent two live bills for the same mill ticket.
  - [x] Check pending and cleared splits against part limits at each change, including same-day returns.
- [x] Compare early, partially corrected and fully corrected collections, review holds and credit.
- [x] Test malformed histories, omitted lines, later revisions and reordered inputs.
- [x] Retain independent balance checks and close on evidence.
  [Checks at `20eedd2`](../docs/delivery/artifacts/c91f8873443d785ed544e8ed8987a70ddfc767ff30078bde874e07289a994dc1) matched 1,572 valid histories and the first over-allocation date in 1,308 invalid histories.

## Fund a shift after the mill corrects its statement (ff-wp-06-fyq.49)

- [x] Show which corrections support a decision. Preserve the old cutoff during replay.
  - [x] Test the cash released, unpaid difference, credit reserve and physical job value separately.
  - [x] Recompute the loan, collection targets, return protection and exported routes.
  - [x] Reject a changed posting behind issued instructions and hold incomplete replay inputs.
- [x] Check dated public reports against independently rebuilt snapshots, including collection and return.
  - [x] Compare 66 reports on 11 dates and payment combinations with the prior CLI.
  - [x] Check all 2,880 application histories at principal limits one cent apart.
  - [x] Independently price the corrected truck list and the $133.87, $133.88 and $133.89 caps.
- [x] Supply a runnable Fork example and explain what must have cleared.
- [x] Run the regression suite, compare ordinary reports and retain the results.
  [All 353 tests passed](../docs/delivery/artifacts/c91f8873443d785ed544e8ed8987a70ddfc767ff30078bde874e07289a994dc1). Ten earlier report digests matched. Sim sheets only, with no live dispatch or bank confirmation.

## Protect a crew list against one returned receipt (ff-wp-06-fyq.46)

- [x] Check mail, CASS, commits, queue, owner decisions and the T08 reroute from the last replay.
- [x] Trace the different effects of cleared, applied and usable receipts on cash and buyer exposure.
- [x] Support one or more named receipts and all cleared receipts at the cutoff.
  - [x] Reject missing, duplicate, pending and already returned names and ambiguous modes.
  - [x] Share the accounting rule for review, disputed, held and unapplied money.
  - [x] Reserve at most one cash reversal and the largest applicable exposure for each buyer.
- [x] Keep the ordinary plan for comparison. Apply limits before issuing any route or changes.
- [x] Replay the decision at the original date, then use the new ledger exactly once.
- [x] Compare actual returned sheets with independent assignment prices, including a shared buyer.
- [x] Document the example, retain evidence and close on verified results.
  [Independent pricing](../docs/delivery/artifacts/15fa23c61feeed6d01464d8c2fb758d64caabd5f4d5279a4def871b3c5c46a4f) at `62484a5` covered 16,777,216 choices. In the crew replay, T08 stayed at Fork after B-2 returned.

## Protect financing and withdrawals against one return (ff-wp-06-fyq.47)

- [x] Size one draw with the reserve unavailable through the entire shift.
- [x] Apply the same reserve across payment delays, cash checkpoints and payout grace windows.
- [x] Enforce credit and cash simultaneously for collection thresholds and caps.
  - [x] Never add hypothetical re-opened balances to today's collection queue.
  - [x] Preserve an opening shortfall, including earlier reserves, transit and the cash floor.
- [x] Replay saved funded decisions, delay scenarios and actual reversals. Refuse changed historical inputs.
- [x] Test the minimum collection at adjacent cents and independently reprice the selected debt.
- [x] Run regressions and keep the dated examples with the verified scope.
  [All 341 tests passed](../docs/delivery/artifacts/15fa23c61feeed6d01464d8c2fb758d64caabd5f4d5279a4def871b3c5c46a4f). All 12 sheet replays kept the same routes and debt events. Extra collections must stay cleared. No live loan or dispatch.

## Replan from the instructions the crew has now (ff-wp-06-fyq.44)

- [x] Inspect mail, earlier decisions, Beads and the resume and delta export paths.
- [x] Identify the conflict between first-plan accounting and the latest issued instructions.
- [x] Rebuild the job at each supplied issue date, in order.
  - [x] Include accepted tickets only through that cutoff.
  - [x] Verify saved trucks on the road against subsequent transit or scale.
  - [x] Reprice the issued shift, including old reserves, credit, holds, locks and change limit.
- [x] Keep the first projection, accepted scale and billing comparisons intact.
- [x] Carry forward only issued routes still at the landing.
  - [x] Apply change limits to the latest list in cash, funding, collection and finance searches.
  - [x] Label the old and new dates in JSON, text and the crew changes export.
- [x] Reconstruct later instructions from the exported changes and test incomplete and stale inputs.
- [x] Publish a working example with multiple revisions and retain replay evidence.
  [Independent pricing](../docs/delivery/artifacts/3f649544106c4290da01f34d2bb62de0b9f1f93881c47035abb206d1fbeeb07c) at `84d28ce` matched all ten cases across 65,536 assignments, including holds, starts and a reroute.

## Resume a financed truck plan (ff-wp-06-fyq.45)

- [x] Read the full original decision and recompute the selected work at the old date.
  - [x] Check loan terms, draws, charges, repayment events, buyer delays and payouts.
  - [x] Use the scheduled after-financing projection for the original comparison.
  - [x] Exclude contingent collections and grace alternatives from the issued list.
- [x] Use the same checks when a replacement was financed.
- [x] Require fresh net spending money after a planned draw or withdrawal. Never carry forecast cash forward.
- [x] Verify loan and date edits, stale routes, invalid documents and unfunded decisions withhold instructions.
- [x] Test cash and financed replans against the same physical work and new funds.
- [x] Document assumptions, run regressions, retain evidence and close the verified tasks.
  [All 331 tests passed](../docs/delivery/artifacts/3f649544106c4290da01f34d2bb62de0b9f1f93881c47035abb206d1fbeeb07c). Two loan schedules matched across 14 payment cases. The operator still supplies net cash after earlier obligations.

## Find the smallest workable payout extension (ff-wp-06-fyq.42)

- [x] Check recent history, Agent Mail, Beads, owner prerequisites and the cash ledger.
- [x] Locate the manual steps between a refused dispatch and a viable set of dates.
- [x] Search all permitted extensions without charging interest twice or changing receipt dates.
  - [x] Keep the opening, floor, fixed balance test, earlier deliveries and crew constraints.
  - [x] Find the earliest safe date of every transfer on the winning routes across all required delays.
  - [x] Combine same-day releases and replay the resulting balances and the fixed cash test.
  - [x] Use the first feasible day of the winner to skip equivalent later choices.
- [x] Return contiguous intervals and explain the first feasible schedule without issuing instructions.
- [x] Test day zero, crossed deadlines, idle and infeasible shifts, delayed buyers and partial dispatch.
- [x] Compare 39 direct dates and all 366 grace settings with independent payment paths.
- [x] Retain the tested scope.
  [Independent calendar replay](../docs/delivery/artifacts/18c8e64123d821874c63fd5afd739af78ccb06b14edf8707bc36342e67f0cb2e) covers South80 at `8055050` with any one mill a day late and no fee for moving payouts.

## Compare grace with collecting old invoices (ff-wp-06-fyq.43)

- [x] Solve the same calendars for a target return with capped and uncapped invoice payments.
  - [x] Preserve credit, receipt allocation, maturity, cash and contribution checks.
  - [x] Reprice conditional routes at exactly the quoted collection.
  - [x] Split windows when either the current or conditional plan ceases to fit.
  - [x] Show the earliest feasible collection and the first window needing no new receipts.
- [x] Test missing and zero collections, adjacent caps and unchanged current dispatch.
- [x] Verify scheduled and conditional choices against direct solves and dated receipts.
- [x] Document the trade between $383.92 and 16 days of grace.
- [x] Run regressions, keep proof and close both tested items.
  [All 322 tests passed](../docs/delivery/artifacts/18c8e64123d821874c63fd5afd739af78ccb06b14edf8707bc36342e67f0cb2e). Three simulated dispatch exports matched and four receipt states reconciled. No live payments or dispatches.

## Fund several withdrawals from one timber shift (ff-wp-06-fyq.40)

- [x] Check Agent Mail, history, Beads dependencies, the dispatch example and debt service rules.
- [x] Read dated payouts and preserve the existing single free cash test.
  - [x] Validate positive whole-cent amounts, reject ambiguous dates and order the calendar.
  - [x] Count each payout once after receipts and debt service, above the job floor.
- [x] Search all cash and drawn alternatives with every date enforced.
  - [x] Bound remaining receipts by date, including shared buyers and late mills.
  - [x] Replay every required case and show the lowest remaining cash and cause per date.
  - [x] Preserve prior truck reservations, locks, credit limits and revision caps.
- [x] Export the calendar with the instructions and withhold impossible orders.
- [x] Check old outputs, day zero, split payments, maturity and dispatch revisions.
- [x] Compare the example with all legal South80 routes and adjacent-cent collections.
  - [x] Check all four timing combinations with a single late mill.
  - [x] Confirm that moving both transfers one day leaves at least $16.29.
- [x] Retain verification output and close the tested scope.
  [South80 pricing and timing replay](../docs/delivery/artifacts/b788ca417876e3bf9cf59654b902f65464c239882962a0b45bb9a4b222745d85) at `ff49477` matched
  all four calendars after checking 6,423,878 routes that fit the intake limits.

## Collect enough to fund the whole calendar (ff-wp-06-fyq.41)

- [x] Find the smallest eligible invoice payment that supports all cash uses.
  - [x] Cover opening costs, restore the right buyer's credit and meet the return target.
  - [x] Search draws and cash across the same due dates, including delay cases.
  - [x] Apply caps to conditional collections and the best achievable fallback.
  - [x] Reprice one cent less and identify the first missed payment or other binding rule.
- [x] Enumerate small routes, cash, loans and buyer allocations independently.
- [x] Confirm conditional routes stay separate from current dispatch.
  - [x] Apply $301.63 to R-1 at fixed job capital and reproduce the conditional routes and debt trace.
  - [x] Compare pending, returned and $301.62 cleared receipts against the full payment.
- [x] Document the operator decision and distinguish payouts from costs.
- [x] Run regression tests, keep evidence and close the verified work.
  All [316 Python tests](../docs/delivery/artifacts/b788ca417876e3bf9cf59654b902f65464c239882962a0b45bb9a4b222745d85) passed. The independent replay
  checked three collection thresholds at adjacent cents and four R-1 payment states.

## Buy capacity now and decide on the stands later (ff-wp-05-5uf.55)

- [x] Identify the gap between locking the first winning bid and picking a bid for both cases.
- [x] Select a common offer with independent, funded schedules under each rate.
  - [x] Include free capacity and validate all prices and fees before ranking.
  - [x] Compare each case with its own best schedule and purchase.
  - [x] Resolve equal worst losses by fee, then by capacity.
  - [x] Measure the reduction in worst loss before rounding, only for feasible pairs.
- [x] Test whether waiting to assign crews can rescue an infeasible fixed plan.
  - [x] Confirm that one later job can still be funded without the early sale.
  - [x] Require two later jobs and check that only a rate-dependent early sale works.
- [x] Verify choices and charges against exhaustive and CLI examples, retain evidence and close.
  [All four replays](../docs/delivery/artifacts/e9e27760efa301602a82dcdb474e869957db1ffd4b0231d0790b84431c45ba85) matched the reported cash and value.
  Waiting to assign crews reduced worst regret by $229.62 in the two-stand Sim example.

## Commit to a funded harvest before rates are known (ff-wp-05-5uf.54)

- [x] Recheck the graph, registered blockers, Agent Mail and the paired stand planner.
- [x] Identify where the current rate comparison gives the planner advance information.
- [x] Build both operating cases on the same physical choices and closing marks.
  - [x] Apply prescription, separation and product limits to both scenarios.
  - [x] Charge each fee once and enforce both dated cash schedules before receipts.
  - [x] Find each best attainable net value over all offers.
- [x] Search for a single offer and stand assignment minimizing the larger exact loss.
  - [x] Reuse the existing row search and budget. Preserve deterministic ties.
  - [x] Verify winning cash, exact regret and removals in both cases.
  - [x] Distinguish a missing benchmark, incompatible choices and exhausted work.
- [x] Connect the two-case decision to the funded settlement comparison.
- [x] Check a compromise, cash and fee boundaries, fractional ties and small exhaustive menus.
  - [x] Match 384 combinations against 18,432 schedule and purchase evaluations.
  - [x] Check that one node below the search requirement refuses the whole study.
- [x] Run the public example and regression tests through RCH, retain the results and document limits.
- [x] Close only the tested Sim scope. Keep the strategic scheduling milestone open.
  The [113 tests on c3277f2](../docs/delivery/artifacts/e9e27760efa301602a82dcdb474e869957db1ffd4b0231d0790b84431c45ba85) include the fixed S1 choice under both rates.

## Price a cut against the best plan retaining that product (ff-wp-05-5uf.53)

- [x] Identify the gap between a stated value target and a feasible retention alternative.
- [x] Hold the chosen product at zero removal on every boundary, keeping other choices available.
- [x] Keep each bid, fee, prescribed regime, restriction and dated cash check in both solves.
  - [x] Count the baseline and all price searches against the same node limit.
  - [x] Compare exact net PV, distinguish a tie and report any missing retention plan.
- [x] Carry the result through settlement feedback and show the selected stands in the CLI.
- [x] Test sub-cent improvements, ties, other products, forced cuts, zero bids and exhaustive choices.
- [x] Retain the example and tests, check documentation and close `ff-wp-05-5uf.53`.
  [Public CLI replay at `229d1d1`](../docs/delivery/artifacts/65bc9d5303abd13e42e511275bf5490515fe00a702a3fadddaefa5b39085d36b)
  matched both adjacent quotes against fresh funded plans. At $77.81 per CCF
  the best plan retains sawlogs while thinning S1. At $77.82 it thins S2 and
  gains five cents after the fee. The $90 crew case has no improvement through
  $130. Both examples use Sim projections and supplied prices.

## Find the minimum quote for a property PV target (ff-wp-05-5uf.52)

- [x] Check peer activity, Beads, recent commits and where price and ownership choices diverge.
- [x] Bind trials to validated projections, unchanged closing marks and one quoted removal product.
- [x] Compare the exact property PV after fees with the requested whole-cent target.
  - [x] Keep prescribed regimes, separation, product flows and dated cash limits in every solve.
  - [x] Account for both base and upgrade nodes across a bounded search.
  - [x] Distinguish zero, first success, insufficient value and no feasible schedule.
  - [x] Report the selected offer and assignments, required opening and whether the product is cut.
- [x] Show the adjacent price decision beside the ordinary report and after settlement feedback.
- [x] Check fractional cents, loan-free opening costs, fee changes, tighter constraints and refusals.
- [x] Compare small cases against all assignments and exercise the two-stand CLI on RCH.
- [x] Document the example, retain verified output and close the Bead with explicit limits.
  [RCH at `229d1d1`](../docs/delivery/artifacts/65bc9d5303abd13e42e511275bf5490515fe00a702a3fadddaefa5b39085d36b)
  passed all 106 tests on ts1, including 38,784 price, capacity and assignment
  combinations. On trj, 11 of those tests hit the ledger's storage refusal 245.
  The corrected CLI replay parsed the reported amounts as integer cents and
  matched all four choices and both changed crew outcomes. The $1,400 target
  needs $93.65 per CCF at $20 opening, including the $1.20 offer. The revised
  crew bill makes the required thin unaffordable. No field or release claim.

## Keep agreed stand treatments fixed (ff-wp-05-5uf.51)

- [x] Locate the tested singleton menu solver and the two-arm property adapter.
- [x] Validate unique stand requirements against projected regime IDs in either order.
- [x] Restrict each affected menu before pricing withdrawals and checking annual limits.
  - [x] Apply the same eligible columns to uniform and independent comparisons.
  - [x] Preserve pair restrictions, funding replay, capacity prices and paid commitments.
- [x] Surface requirements in the CLI and reject changes during repricing.
- [x] Check a $1.20 capacity purchase at $19.99 and $20.00 on the two-stand fixture.
- [x] Record the fixed menu, dated cash and harvest rules in the valuation contract.
- [x] Exercise the S1 commitment and compare menus against exhaustive funded choices.
- [x] Retain RCH results and close `ff-wp-05-5uf.51` with the simulation limits.
  [RCH on `530d831`](../docs/delivery/artifacts/177dbe02d614149cdf268ec372d625c8c291904f80bdd2627ef95a212e0410d8)
  passed all 98 tests across six targets. With S1 required and simultaneous cuts
  excluded, 217 ft³ is the minimum capacity. The $1.20 purchase leaves enough
  cash at $20.00 and falls short at $19.99. These are Sim choices only.

## Separate harvests across specified stands (ff-wp-05-5uf.50)

- [x] Check the ready queue, peer ownership, previous property work and physical search.
- [x] Validate named unordered pairs and positive intervals against the mapped stands.
  - [x] Count every boundary with positive removal across all products, including year zero.
  - [x] Compile incompatible arms into bounded rows. Preserve the original solver work limit.
- [x] Keep volume, conflict and funded rows distinct through search and repricing.
  - [x] Recheck the chosen paths, including revised schedules and paid capacity offers.
  - [x] Report pair compliance for the independent plan and any feasible selection.
- [x] Expose repeatable controls on the ownership example and document a reproducible run.
- [x] Check exact optima, infeasibility, malformed inputs, funding, offers and the example via RCH.
- [x] Retain results, verify hashes and close `ff-wp-05-5uf.50` with limitations.
  The [same six targets](../docs/delivery/artifacts/177dbe02d614149cdf268ec372d625c8c291904f80bdd2627ef95a212e0410d8)
  include three comparisons with every assignment, unrestricted, with two
  overlapping pairs, and with those pairs plus a fixed job. Each checked 2,688
  assignments, 336 offer menus and 3,864 capacity points. At 1,000 ft³ the
  pair restriction alone changes the choice from both thins to S2 only.
  No spatial or regulatory determination was made.

## Limit changes to outstanding dispatch instructions (ff-wp-06-fyq.39)

- [x] Trace the original instructions through the T05 replay and identify three changed loads.
- [x] Compare only unfinished trucks against their original ship or hold decisions.
  - [x] Validate a whole count, including zero. Preserve all existing locks and search limits.
  - [x] Count a reroute once. Keep identical trucks distinct when original assignments differ.
- [x] Enforce the limit inside cash, funding, collection, financing and deadline searches.
  - [x] Check every repriced winner. Treat an unavailable reference comparison separately.
  - [x] Explain infeasibility and withhold both dispatch and changed instructions.
- [x] Export only changes and reapply them to reconstruct the full dispatch.
- [x] Compare all small assignments and exercise zero, one, nonbinding and unfunded cases.
- [x] Document the crew decision and close `ff-wp-06-fyq.39` on `4beb184`.
  The [independent comparison](../docs/delivery/artifacts/510c708b76fa24f72dd6d87a7ecc8aaaa5926342c67881f79a1569fe0c00aaf6)
  checked 65,536 assignments and all 27 choices across three funding scenarios and nine limits.
  One case was infeasible. Reapplying the exports recovered the 26 feasible dispatches.
  Checking all 25 single changes or unchanged plans at each neighboring cent confirmed
  $1,248.98 needed to earn $2,806.72. No orders were issued.

## Reserve trucks on the road before issuing new work (ff-wp-06-fyq.38)

- [x] Recheck active agents, recent changes, CASS and the dependency queue.
- [x] Reproduce T05 being sent again on November 30 at `aa605d6` with $3,500.93 still available.
- [x] Accept explicit loads on the road with a verified original dispatch.
  - [x] Validate identity, committed mill, locks and exclusivity with accepted tickets.
  - [x] Charge common and grade slots at the actual destination. Block accidental full redispatch.
- [x] Reuse ticket pricing to reserve commissions, logging, haul, first setup and marginal timber.
  - [x] Deduct from opening job cash only. A net budget already excludes earlier costs.
  - [x] Preserve buyer overages in collection targets and shared credit limits.
  - [x] Keep estimated earnings separate from accepted results, invoices and debt service.
- [x] Compare pending trucks with subsequent matching and changed scale.
  - [x] Verify fee and credit boundaries, carry through the stumpage minimum and test locked work.
  - [x] Check empty and malformed files, capacity, ordering, CSV output and manual equivalence.
- [x] Close `ff-wp-06-fyq.38` on `4beb184`. All [310 tests](../docs/delivery/artifacts/c4956dfe137603f616ab59f3727c1b2b0832e405a89a4787bbd3af2ce37cf6c1)
  passed. The README replay reserves $530.88 and $1,344 of credit for T05 without
  issuing it twice. Verify all 369 artifact hashes, both close records and the Beads graph.
  The ready queue is empty. The replay requires explicit truck identities and a cash origin.

## Compare planned loads with scale, invoices and revised earnings (ff-wp-06-fyq.37)

- [x] Identify the cutoff gap between three accepted Valley tickets and the December 1 invoice.
- [x] Tie each actual delivery to original dispatch gross, grade, quantity and destination.
  - [x] Separate scheduled changes from additional wood sent despite a hold.
  - [x] Check invoice identity, missing and zero amounts, underbilling, excess and review status.
- [x] Compare the original job projection to the current contribution and feasible new plan.
  - [x] Include loan charges and covered delays. Suppress projections for unfunded shifts.
- [x] Export a separate progress sheet and exercise the human view and JSON amounts.
  - [x] Check offsetting errors, empty periods, reordered sheets and both sides of posting.
- [x] Close `ff-wp-06-fyq.37` on `4508234`. All [300 tests](../docs/delivery/artifacts/ffbb481b655cd5b8153496005068f833fc2504cb9c6f9bf869d54113e15283b4)
  passed. The three tickets moved from $3,500 unbilled to invoiced on December 1.
  Moving $1,100 between lines left the invoice total unchanged and flagged the entire bill.
- [x] Verify both closure records, all 367 artifact hashes, the dependency graph and the empty ready queue.
  Keep the static check run separate so it can cover the committed tracker and evidence.

## Resume dispatch after accepted deliveries (ff-wp-06-fyq.36)

- [x] Review the queue, recent commits, session history, peer activity and outstanding gates.
- [x] Reproduce T02 and T11 appearing again on November 30 with the unchanged $3,000 proposal.
- [x] Read the original cash dispatch, with or without opening job capital.
  - [x] Check every load, source, route, commitment, amount and cutoff against original pricing.
  - [x] Refuse unsupported prior financing, changed input or a partial replacement dispatch.
- [x] Match all newly accepted deliveries, including those without invoices.
  - [x] Require one load per mill and ticket, preserve ticket zeros and check signed tract.
  - [x] Charge actual mill and product capacity and reject overruns or broken locks.
  - [x] Show changed destinations, grades, weights and loads originally held.
- [x] Run the existing cash, credit, funding and financing logic on unfinished loads only.
  - [x] Compare with manually reduced inputs and verify job reserves stay counted once.
  - [x] Exercise progressive dates, a completed shift, locked work and unsafe inputs.
- [x] Document the replay and reproduce it from the example sheets.
- [x] Close `ff-wp-06-fyq.36` on `4508234`. The [replay and exhaustive comparison](../docs/delivery/artifacts/3e56f29b1f1c58dfcbdfea4cd0e1b53d456b7313cc0c486bd7693e121bb3fb64)
  found 2,427 feasible assignments out of 262,144 and exactly one best plan at $3,583.45.
  A second dispatch conserved available cash and projected job contribution through 11 deliveries.
  The original dispatch must use cash. Confirmation of physical ticket identity remains with the operator.

## Protect spendable cash by a deadline (ff-wp-06-fyq.35)

- [x] Confirm Local wins on earnings but has only $2,176.65 free at day 15 on `86ce5b1`.
- [x] Read a day and exact USD floor with financing. Preserve existing behavior without a deadline.
- [x] Search other routes within each facility and for cash alone. Reprice the winner.
  - [x] Count available opening money and released receipts through the requested day.
  - [x] Include day zero, payment rounding, the worst covered delays and slips beyond maturity.
  - [x] Carry the same condition into capped collection goals and one-cent explanations.
  - [x] Identify the binding case in the report. Prevent an infeasible dispatch export.
- [x] Test the real example and contrast with exhaustive small assignments.
  - [x] Check day and cent boundaries, shared payers, locks, replay and invalid arguments.
- [x] Keep the original two-million-node limit. The first six-day delay search hit it.
  Prune branches that cannot cover the deadline even before interest. Confirm the held
  shift and the exact $493 collection needed to earn at least $400 on one truck.
- [x] Close `ff-wp-06-fyq.35` on `76dc455`. The [executable comparison and output](../docs/delivery/artifacts/0d0de9a8a445cf4d5212a59b70169efbc3a13be9bb26d79cb45fa02a4fc1f7ba)
  replayed eight CLI examples and checked 189 legal assignments across 16 schedules.
  All 100 offer decisions matched, including 48 feasible offers. A second run gave identical output.

## Use the job's reconciled cash to plan a shift (ff-wp-06-fyq.34)

- [x] Recheck Agent Mail, history, recent work and the ready queue. Claim the missing handoff.
- [x] Reproduce the rejected `--job-cash` option on `d20ec6a`. Trace receipts, disputed items,
  service claims, purchase reserves and buyer credit to the same cutoff.
- [x] Accept either a net budget or capital at inception. Protect an optional cash floor.
  - [x] Show the receipt and reserve breakdown, signed remainder and shortfall.
  - [x] Reuse one reconciliation in cash, finance, funding and collection decisions.
  - [x] Make cash deficits bind before a draw, including a zero fee and no committed trucks.
  - [x] Preserve conditional credit restoration and apply each payment to cash once.
  - [x] Keep current dispatch separate from hypothetical collections and label both CSV modes.
- [x] Compare with manual net budgets and replay clearance, return and restricted funds.
  - [x] Reprice a signed deficit and exact rescue, including one cent less, caps and locks.
  - [x] Check excess cash, zero, input errors, reserves and CSV refusal.
- [x] Close `ff-wp-06-fyq.34` on `76dc455`. All [292 tests](../docs/delivery/artifacts/2392f798b4b45d1c9172b1a7c0c9ec7367fab0f14559a1411b32c1a18d3f1cfb)
  passed, including 43 next-load tests. At the same $500 floor, five loads fit before
  clearance, seven at clearance and five on return. The $100 deficit must clear before
  the $35 fee. The initial fee search hit the node limit. Exclude unaffordable fees before routing.
- [x] Document both workflows in README. Verify all 365 artifact hashes, both close records,
  the dependency graph and the empty ready queue. These are offline scenarios only.

## Journal the exact saved episode (ff-wp-07-i05.43)

- [x] Confirm the ordinary journal requires re-entering bids on `f52269d`. Claim the handoff and
  coordinate with peers. Keep the native checks serial.
- [x] Read an ordinary sale once before starting Git or Cargo. Reuse its original bytes and selector.
  - [x] Reject unsupported combinations, duplicate fields, unknown policies, bad terms and missing cases.
    On `c68db3f`, 14 rejected requests with an empty executable path produced no proof. All 281
    Python tests passed. That run preceded the cleanup repair.
  - [x] Preserve the first report identity when its file is replaced between read and posting.
  - [x] Use the same pinned native terms check, FA arithmetic and journal path as a generated sale.
- [x] Check the exact saved report and a formatting-only variation against the same bids.
  - [x] Verify the invoice and closing exports after removing the scratch journal.
  - [x] Reject a one-cent understatement and regenerated bytes. Check 1,600 tonnes stranded
    on a partial sale and no posting on an empty one.
- [x] Exercise the command-line refusals and the native journal and proof functions. Retain the
  [282 passing Python tests](../docs/delivery/artifacts/e69c7c4ec2605164a0ec7f16547f366cabaa5b6e93e36323f9c5cdaffa761f15)
  and [native replay](../docs/delivery/artifacts/4e5e7aca26fcd4c48cb75d871e8b1b88f8cc361e90ccdbfabdffacc150c26fd0)
  on `cc22c8e`. The positive replay reused one built episode. No authentication of the source,
  real payments or production journals. Closed `ff-wp-07-i05.43`.

## Carry a prior mill closure into the next cut (ff-wp-07-i05.42)

- [x] Check the active gates, recent sessions and commits. Claim the missing Sim handoff and reserve paths.
- [x] Reproduce rejection of `nominal:A` on `a3c1fcc`. Find the three all-open selections in the
  first-sale audit, journal and verified repricing.
- [x] Select one audited assignment by policy and closed mill. Retain ordinary all-open selectors.
  - [x] Match the native mill name grammar and reject unknown or ambiguous assignments.
  - [x] Bind the delivery rows, debtor schedule, cash troughs and invoice slots to the same case.
  - [x] Keep every second-cut closure separate from the selected first-cut closure.
- [x] Carry the selector through ordinary and advance receipts, settlement and proof verification.
  - [x] Reject the wrong assignment before any build. All 22 next-cut tests passed at `a3d930e`.
  - [x] Recheck statement, deliveries, applications and closing balances after native verification.
- [x] Compare both policies and simulate a change of debtor and scheduled date.
  - [x] Check scheduled cash, a partial early payment, remaining invoices and credit before and after.
    The first run on `f52269d` observed 960,000 cents from P on day 30 with A open, and none from Q
    with A closed. Q paid 720,000 cents early and the remaining 240,000 on day 61.
  - [x] Diagnose the first RCH job `30158497307952345`. It reached all four new balances and all
    six archived comparisons, then exited 1 on a stale NFS handle during checkout disposal.
    Failure acknowledged and staging released. No gate or completion credit from that attempt.
  - [x] Bound retries to temporary checkout disposal on ESTALE only. Check that the directory is
    actually gone. Test permanent failure, other I/O errors and a replay failure on `cc22c8e`.
  - [x] Recover RCH `30158497307952383` after disk monitoring failed. Exit 120 with release.
    No assertion result. Wait for worker availability before the next run.
  - [x] On `cc22c8e`, RCH `30158497307952408` completed all four schedules, two journals,
    four verified balances, three assignment refusals, six archived comparisons and nine
    archived refusals. Exit 0 with acknowledgement and release.
  - [x] Run the CLI refusals and Python suite linked above. Document the worked scenario in README.
- [x] Close `ff-wp-07-i05.42`. Check all 363 artifact hashes, Beads structure, dependency
  cycles, working changes and the ready queue. Notify peers of both results. No gate credit.

## Limit collections to the amount each buyer can pay (ff-wp-06-fyq.33)

- [x] Confirm South80 has $1,780.80 eligible at PineCo. At `169c696` a $900 promise cannot cover
  either the $1,207.21 cash plan or the $1,074.01 six-day target. Claim the gap and notify peers.
- [x] Validate repeatable limits by known buyer and exact cents. Reject misuse, duplicates, unknowns,
  invalid amounts, and CSV export of proposed shipments.
- [x] Keep eligible balances and current cash unchanged. Limit new receipts across all invoice parts.
  - [x] Restrict the cash and buyer credit used during the search, including over-limit buyers.
  - [x] Reserve the minimum required from each buyer, then use oldest eligible parts for the rest.
  - [x] Rebuild buyer headroom and verify ticket costs and each payment against the allowed amount.
- [x] Apply the same limits to cash steps, dated loans, delayed payments and the cash alternative.
- [x] Find the best feasible shift when the target is out of reach and show the remaining gap.
- [x] Reapply example payments, verify present decisions stay unchanged, check caps one cent apart
  and enumerate constrained splits, including a buyer who pays nothing.
  At `56a3dd9` the six-day plan returned $5,113.38 at $898.94 and $5,113.39 at both $898.95 and $900.
  A separate 96-case cross-check of two competing credit lines compared 2,390 payment splits,
  28,241 feasible route assignments before funding and 131,140 schedules. No mismatches.
- [x] Document the example and retain the [capped shift calculation](../docs/delivery/artifacts/f489da41c18ed4d67acd0cd59e0fd3d6c8c590cb3f10bfa8e9bec1b8c726bb2e)
  and [277 passing Python tests](../docs/delivery/artifacts/8ea3701f9e6cbb3edd6dff5590bcb72b874e9230dd53329786212427d27ed52f)
  at `56a3dd9`, including 33 next-load tests. Five uncapped reports matched earlier bytes.
  The combined 365-day and single-mill stress case also ran on the example. All amounts are simulated.
- [x] Recheck 879 issues, 624 plan beads and 361 artifact hashes. No structural problems, cycles or
  mismatched hashes. The ready queue was empty. Live Week-1 evidence and registered CI remain open.

## Check all mills paid by one buyer before financing a shift (ff-wp-06-fyq.32)

- [x] Check the ready queue, borrower and buyer paths, prior issues and mail. Claim the offline gap.
- [x] Reprice the existing $5,175 example at `68dcdf7`. The $883.82 collection works if either
  mill pays a day late. When Union delays both, the draw misses maturity by $0.65 on day one
  of delay and $3,407.35 on day six.
- [x] Connect `buyers.csv` to the receipts used for debt service.
  - [x] Round the installments of each routed mill once. Move every installment of one buyer together.
  - [x] Aggregate coincident payments and check every whole-day slip through the requested duration.
  - [x] Preserve single-mill cases, current limits and cash options. Test combined coverage independently.
- [x] Apply the same repayment cases to loan choice, the least collection, replay and the one-cent check.
- [x] Report buyer, mills, delay and payment events. Export only current, feasible routes and label coverage.
- [x] Check deadlines, cash ties, fees, locks, rejected flags, shuffled sheets and the old output format.
- [x] Compare with exhaustive small markets, including split collections. Apply the example payments to
  copied sheets and rerun the ordinary solver both at the minimum and a cent below.
- [x] Document and verify the $5,175 example on `169c696`. With up to six days of delay,
  the [repayment and invoice detail](../docs/delivery/artifacts/58d2dd69f03f7a4581db86019a1fff492cd1c97f10cb83c169e1cf92af10df49)
  shows $1,074.01 to clear and a $5,070.63 Season draw. Worst case $5,292.32.
  [All 275 Python tests passed](../docs/delivery/artifacts/a749b6ef2c1803d7ac8e04a893d790512082d5e33e6b3bcd6ddeedcf0b790221).
  Original scheduled and single-mill JSON and single-mill CSV matched `68dcdf7` byte for byte.
  These are supplied terms for one delayed buyer at a time. No defaults, actual loans or live deliveries.

## Keep the last complete forecast chain after a short write (ff-wp-03-bmd.21)

- [x] Reproduce the partial batch on `fa1b8dd`. A 4,096-byte process limit leaves a partial line.
  The first command exits 5 and the unbounded retry refuses 218 for a missing LF.
- [x] Claim the bug and coordinate the shared Python paths.
- [x] Preserve the old prefix and publish only a complete, synced successor under the chain lock.
  - [x] Reject hard links and symbolic links before a local witness push or file replacement.
  - [x] Preserve access mode and recheck the exact prefix and locked file before publication.
- [x] Interrupt both a first and a subsequent batch with real file limits. Check exact golden bytes on retry.
  At `64acf04` the first failure leaves zero bytes. Retry writes 4,546 bytes. The next interruption
  occurs 80 bytes into the second new forecast. Only the two original forecasts remain visible.
- [x] Interrupt receipt publication after a local Git push. Recover the original commit and one receipt.
- [x] Verify competing writers, stale hooks, retries, daily push and the Week-1 handoff at `64acf04`.
  [271/271 repository tests](../docs/delivery/artifacts/7c138e3044959819833a46260aa6e71e24f205e4ca88efb664417e8f76b06c24) include 50 bootstrap tests.
  [117/117 Week-1 tests](../docs/delivery/artifacts/7158730fa4948b82a87c24510c688c784f529ed00d1dd9db9e638793c9d38279),
  [31/31 self-tests](../docs/delivery/artifacts/7c273d8e64a588e632ad45191aab8d4e6d26e265f18b5f101dab7382be12b3b1) and
  [11/11 end-to-end steps](../docs/delivery/artifacts/1b748b84c4b43ad395d9b2f66b54af1c907cb9e6108ebfd53a081cc6fcc9ac3b) passed.
- [x] Document space needs and limits. These tests use local Git fixtures and process file limits.
  Live delivery, owner-approved inputs and storage recovery after a power failure remain unverified.

## Use the archived source evidence in the Rust forecast importer (ff-wp-08-w8c.15)

- [x] Locate the missing connection. The owner example always passed default import options.
- [x] Claim the offline work, reserve the Rust paths and coordinate the builds with peers.
  After an hour on the earlier revision, request a separate worker for the changed importer.
- [x] Read the complete archive input set before opening the store. Reject incomplete options.
- [x] Load the exact frozen stream population with safe filenames and real content SHA-256 values.
- [x] Use one archive check for command-line inputs and the library recheck during import.
  - [x] Preserve quoted commas, validate the cited column and reject missing or swapped releases.
  - [x] Match the resolver, lane and region together and check the segment lane before writing to CAS.
  - [x] Check calendar dates against quarters, finite values, paired scores and positive spans.
  - [x] Add cases for corrupt capture arrays, duplicate IDs and the original no-archive command.
- [x] Document operator usage and include the command's tests in the ledger suite at `fa1b8dd`.
- [x] Run the Python golden archive and command argument tests on RCH, including a read-only
  registry import that must stop on an incorrect region before creating any files.
- [x] Exercise the two ledger writer tests on ext4. Check an unchanged head on a bad citation or
  later market mismatch and four registrations after correcting the region.
- [x] Fix the test helper's overlapping borrows from job `30158497307952078` in `14ec885`.
  The first retry stopped at disk admission. RCH job `30158497307952100` then passed
  [32/32 bootstrap library cases and 1/1 command case](../docs/delivery/artifacts/014b517d2ed74895ceaf9e36016012705cc066881e997cbb2a72560193f24a9e)
  on that revision. Exit 0 acknowledged. The filter excludes 344 other ledger library tests.
- [x] Retain results, recheck tracker consistency and report evidence and limits to peers.
  The archive tests use frozen and synthetic inputs. No owner import or live witness took place.

## Verify multi-day forecast inputs across publisher revisions (ff-wp-03-bmd.20)

- [x] Check the live graph, coordinate the build lane, reserve the files and claim the offline integration.
- [x] Reproduce the two-batch failure with the current capture and the stale-input false positive with a union.
- [x] Keep the chain, info files and witness protocol byte-compatible.
  - [x] Register a per-batch copy of the supplied capture under the existing append lock.
  - [x] Recheck prior batches, handle an interrupted write and reject a conflicting retry without replacing bytes.
  - [x] Check each batch separately during verification, even if its information set was already seen.
  - [x] Check the history before a daily push or recovery, keeping capture files out of Git.
- [x] Test a real loopback revision, frozen forecast bytes and a disposable bare witness.
  - [x] Exercise missing, swapped, invalid, shared and conflicting input arrays, including identical retries.
  - [x] Confirm that two new writers cannot mix a chain and a capture list.
  - [x] Force a 4,096-byte file limit. Initially the truncated capture made a retry fail. Publish only
    fully written files by hard link and recover without removing evidence.
  - [x] Recheck old single-array verification, snapshot hashes, baseline pairing and the golden archive drill.
- [x] Document the operator commands, evidence limits and previous-chain migration.
- [x] Close with the [267 repository tests](../docs/delivery/artifacts/7d25d12b1ed5caedf2884c5d58f4b9cb71aee081e9f603ea26c8779e2aecf439)
  and [117 Week-1 tests](../docs/delivery/artifacts/55ad192364758eaca029c2f19c60b11d4941f759db129165ec1db62cc6afed70)
  on `271bfae`. The 46 bootchain cases are included in the 267. Self-tests passed 31/31 and
  archive steps 11/11. The graph check covered 876 issues. Native tests are tracked separately.

## Retry pending Week-1 releases without revising completed captures (ff-bd-115-btm)

- [x] Claim the unassigned Week-1 work. Reproduce the full retry on `a17466e` with nine captures and
  one outage. Twenty requests replaced the TTPT receipt and the handoff refused the new vintage.
- [x] Verify the prior receipt and status population under the writer lock before requesting a retry.
- [x] Fetch only pending rows, including a fresh transfer after a terms re-pin. Preserve holds on failure.
- [x] Exercise the ten-release handoff in both orders. Compare receipt bytes and bootstrap hashes.
- [x] Check corrupt and missing evidence, changed inputs, repeated retries and the ordinary refresh path.
  All 114 Week-1 tests passed on the code committed as `dba054d`. The repository suite passed 260 tests.
- [x] Include all mapped consumers on pending rows. On `dba054d` the BCTS outage omitted BD-114 from
  the summary even with the same explicit consumer file that held BD-114 in the handoff. On `da0d80a`
  the report holds BD-104, BD-110 and BD-114 until recovery. Both TTPT releases must recover
  before their shared forecast hold clears.
- [x] Verify the [Rust handoff](../docs/delivery/artifacts/3af3a8344717c11bcb029f85446fd612d82a46f499c32701af704472c082a81e)
  at `dba054d` on RCH. Job `30158497307951794` finished and was acknowledged with exit 0.
  The log checker reconciled both ten-release rosters, nine staged rows and nine distinct boot hashes.
- [x] Retain [116 Week-1 tests](../docs/delivery/artifacts/11cf6667668ed9f5f00e9c9b928a3053b5f0d004e4176528e8bc983bbdcc5afa)
  and [14 loopback steps](../docs/delivery/artifacts/b30852dad8c58b75343a72c0f4ed1bbc8cdc1dad186ebbaa2facc3bc379d167f)
  at `da0d80a`. The 260 repository tests and 11 bootstrap steps passed. Each retry requested only
  BCTS and its terms. The same nine original receipts survived in each manifest order.
- [x] Rehash 349 retained artifacts and check all 874 issues. No mismatches or dependency cycles.
- [x] Confirm the ledger golden decode attempted at `dba054d`. It passed on `14ec885` above.
  Cancel the superseded decoder-only run on `2c2f7bc` after the newer revision passed.
  RCH recovery on `30158497307951878` acknowledged 120. That run has no test result.
- [x] Run the full ingest library from the Week-1 retry work. After earlier disk refusals,
  RCH job `30158497307952113` on `14ec885` reached Cargo and exited 0, acknowledged.
  [415 passed, 0 failed, 1 ignored](../docs/delivery/artifacts/09f7bb5b00dd3fc1335aadac29391e0e199f684ef423d95f8127044ffe66b485).
  This includes the Python-to-staging handoff. The held-out corpus access test requires
  a second OS user without custody access and an isolated directory provisioned by the host.
- [ ] Live BD-115 still needs the approved population, publisher contacts, terms pins, approved curl
  and a capture by the mirror role. No sources are active. The handoff refuses with six missing
  launch streams, an unreviewed selection and a draft consumer map. BD-110 verifies separately.

## Recover a received forecast after the next batch arrives (ff-wp-03-bmd.19)

- [x] Check robot triage, plan, ready tasks and available hosts. Keep the live requirements open.
- [x] Claim this offline change, reserve the registrar, tests, README and TODO, and inform both peers.
- [x] Reproduce both failures on disposable Git at `6b8a58b`. A retry replaced the first two forecasts'
  commit with one covering all five. The remote also received an unrelated committed file.
- [x] Verify the current chain, information files and optional retained head before any Git write.
- [x] Compare the actual receive ref to the saved commit and check its blob against the chain prefix.
  - [x] Refuse to replace a pending witness when the file grows. Preserve unchanged retries.
  - [x] Keep unrelated history local, including a file removed before the push.
  - [x] Reject stale, malformed, duplicate and mismatched recovery requests before invoking the hook.
  - [x] Check differing fetch and push URLs, multiple destinations, and a refused push followed by retry.
- [x] Bind the manifest to the received prefix. Append at the current sequence under the existing lock.
  - [x] Verify that the next push covers only the remaining information sets.
  - [x] Test concurrent edits and stale pins. Recover 0 and 1. Only 2, 3 and 4 are late on the next push.
  - [x] Register three pairs through the CLI with the middle reply lost. Recover through 4 with 5 and 6
    deferred. Verify six forecasts, three receipts, no deferred lines and the original information sets.
- [x] Describe the dedicated repository, hook, two different pins and recovery in the README.
- [x] Retain [39 bootchain tests](../docs/delivery/artifacts/3c2201de0dcce66c3c270850cf962c2724d75241a8c2611eef7b80c303285c30)
  on `99f60b6`. Repository Python passed 260/260 including 62/62 seeded defects. Week-1 passed
  106/106, registrar self-tests 31/31 and bootstrap 11/11. Local Git and synthetic tokens only.
- [x] Update BD-116, close the offline change, notify both peers and check 874 issues, 346 artifact
  hashes and 224 output references. Keep live owner inputs, signing and import open.

## Register a supplied forecast before the first witness (ff-wp-03-bmd.18)

- [x] Recheck robot triage, plan, ready work, host roles and the Week-1 decisions. Keep BD-021, 115,
  116 and 444 open for their own inputs. Claim the offline registration work and notify both peers.
- [x] Trace BD-116 into BD-289. On `73c965b` the public registrar could only write fixtures. Reproduce
  a broken first sequence growing to two lines and a resolver accepting a different market's lane.
- [x] Read an operator batch through the existing CLI. Keep the generated line and information formats.
  - [x] Read frozen identifiers as rows. Bind each question to source, series and window.
  - [x] Register from a loopback Week-1 export. Reject the old TTPT hash after the publisher revises it.
  - [x] Link candidates to earlier comparators in the same question without precomputing hashes.
  - [x] Check the whole prefix and proposed batch before writing. Keep previous input files across revisions.
  - [x] Distinguish an identical retry from conflicting reuse, including after a receipt. Test concurrent calls.
- [x] Match the first four retained forecast lines and both information files byte for byte.
  - [x] Refuse malformed laws, identifiers, order, input sets and changed or damaged history.
  - [x] Alter the unwitnessed last forecast while keeping every link valid. Refuse it with a retained head.
  - [x] Reproduce a trailing newline and an oversized denominator passing the ratio decoder. Refuse both
    and an out-of-range numerator. Check 41 null substitutions before any chain or information file appears.
  - [x] Rehearse register, verify, local Git push, synthetic receipt and retry. Confirm first coverage.
  - [x] Run the documented example. Pass 10 new CLI tests, 31 self-tests, 11 bootstrap steps and 106 Week-1 tests.
- [x] Pass 251 repository tests and all 62 seeded defects. Match all 14 frozen file checksums.
- [x] Close the offline bead with [commands and results](../docs/delivery/artifacts/4a388dfc539265ba1a1291be423ff67c939c55817c282fbf1885ea52cb816f8e)
  on `306a066`. Recheck 873 issues and all 345 artifact hashes. Notify both peers.
  Live capture, actual witness signatures, native import and prospective eligibility remain unverified.

## Replay the verified timber balances with a single episode build (ff-wp-07-i05.41)

- [x] Refresh both robot rankings, ready work, host roles and the original terminal records.
  BD-021 needs a registered build host. Keep the live Week-1 and M1 decisions with the owner.
- [x] Check the local FA commit and tree against the pinned pair. Reserve the replay files and notify peers.
- [x] Trace Cargo through the example, invoice terms, original assignments, revised bids and closure plans.
- [x] Let Cargo supply the locked episode executable to the replay. Keep standalone execution available.
  - [x] Use the same executable for new bids, the earlier sale and every terms check.
  - [x] Verify every mill closure, all 3,200 tonnes, the unchanged proof and the extra closing receipt.
  - [x] Start the direct example run remotely without the preliminary xtask compilation.
- [x] Reject invalid runner inputs. Preserve the original standalone path to the Cargo example.
- [x] Reproduce acceptance of fractional-type settlement cents at every stage, plus uncaught type errors.
  Require positive integer cents equal to the unapplied amount before using any stage.
- [x] Reproduce Git invocation for five unusable handoffs. Inspect all proof digests, the stage,
  prior bytes and assignment before the build. Keep both original documents for the native check.
  - [x] Check missing proof, swapped or changed receipt, absent stage, wrong choice and altered sale
    with an empty executable search path. Leave a post-build replacement check for the native run.
- [x] Pass [18 next-cut tests](../docs/delivery/artifacts/fc22b7636fadf05d76a09fdb537ff6d71b9808066b79fff33f60a315aa3285ea) and
  240 repository Python tests. The separate scenario suite detected all 62 seeded defects.
- [x] Trace the refusal in RCH job `30155592936990073`. The episode, verifier, money oracle and
  reference built. The first inventory failed before pricing. Exit 1 acknowledged, source and pair released.
- [x] Reproduce a single write creating both `closing.receipt` and `._closing.receipt` on the worker volume.
  - [x] Separate the small local handoffs from the assigned build space. Inspect them before building FA.
  - [x] Restore the three archived handoffs and plant a hidden file in each. Keep all three refusals.
  - [x] Pass 19 focused tests, all 241 Python tests and 62/62 seeded defects at `201ac9b`.
- [x] Verify all six scenarios, nine refusals, a replaced closing receipt and both schedule endpoints.
  - [x] At issue, day 30 and closing the receipts total $0, $7,200 and $9,600. Only $2,400 arrived at closing.
    Q still owed $2,400 on day 30. B's extra cent per tonne required another $32 with A closed.
  - [x] Reconcile all 19 plans to 3,200 tonnes and zero at each closed mill. The $4,038 joint collection
    covers all four three-mill plans without a new payment.
  - [x] Retain the [native output, source, runner and commands](../docs/delivery/artifacts/e0be88f48315070c056ce531b49c2cb9aa89f1e888ede213668841bc9793d618).
    RCH `30158497307951201` on `201ac9b` exited 0, acknowledged with source, pair and staging released.
    Cargo ran the example directly. The separate ignored xtask wrapper was not exercised.
- [x] Update usage, close the Sim bead and notify both peers. Check 872 issues, 344 artifact hashes and
  222 output references. Leave real payments, authority and production books outside this evidence.

## Keep WA DNR and BCTS in the same auction sample (ff-wp-03-bmd.17)

- [x] Recheck the BD-116 input columns, B3D-WP-03-52 and the combined auction design in §10.9.
- [x] Reproduce the double-counted initial observation and a duplicated sample becoming admissible.
- [x] Claim this offline slice, reserve the two new paths and inform both peers.
- [x] Reproduce one stream replacing the other through the CLI at `d990fe6`. Keep original file digests.
- [x] Group by frozen lane and balance once. Test reversed order, equal sale IDs, ties and auditable drops.
  The same inputs now keep four outcomes in two quarters. Previously the tool kept just the two WA sales.
- [x] Preserve each stream's spans. Check SD = √(35/3), F = 5, estimated correlation = 2/3 and
  the upper limit by inversion of the F(1,2) CDF. Check 256 shuffled samples independently.
- [x] Validate required rows, sale uniqueness, chronology, score pairs, units, span inputs and missing files.
- [x] Check the eight-column diagnostic on known values. Avoid pooling raw monetary prices across units.
  Values 1, 5, 9, 1 give differences 0, 0, −2, 4. SD is 2.517, previously 3.202.
- [x] Verify the original report bytes and the Week-1 handoff. Week-1 passed 106/106, repository discovery
  passed 237/237, the registrar passed 31/31 self-tests and the bootstrap harness passed 11/11 steps.
- [x] Retain [12 CLI tests](../docs/delivery/artifacts/ec323f74e8dc120ca412d76b0550bd14f34f849f0b35b54af95e80109aed7ebe), check
  872 issues and all 341 artifact hashes. Notify peers. Owner inputs and native import remain open.

## Keep the first forecast witness valid at import (ff-wp-03-bmd.16)

- [x] Refresh robot rankings, host roles and RCH capacity. Claim the offline handoff and notify peers.
- [x] Reproduce three late registrations becoming zero after editing only the final receipt's time at `94f84b6`.
- [x] Require the witness source and both timestamp bounds to match the GitReceive token on append and replay.
  - [x] Refuse shifted, widened, ill-typed and incomplete evidence. Keep genuine late receipts and report 225.
  - [x] Check monotone heads and compute the exact set of information files covered by each receipt.
  - [x] Check 225 overlapping prefixes. Compare deferred forecasts, next information sets and first witnesses.
  - [x] Enforce the committed Strict start without a publication date. Reject equality at the deadline.
    The three supplied availability rows remain late. The baseline at sequence 2 is late too.
- [x] Check the chain before the daily push. Commit just the chain and check the pushed blob, commit and ref.
  - [x] Exercise staged unrelated work, a retry, an invalid chain, seven hook failures and a concurrent edit.
- [x] Regenerate examples. Forecast and archive bytes are unchanged. Independent `b3sum` and Python agree
  on the final line digest `ba5b77ac463d7128dadaad4471ebec9113098a356d7d44a330113902c5b51758`.
  - [x] Check point times in the Rust fixture reader at `126d328` and submit the native test on RCH.
  - [x] Confirm `bd116_python_goldens_decode_in_rust` on an admitted worker. It passed on
    `14ec885` in `30158497307952100` above. The first request stopped at disk admission
    (120, acknowledged) and the retry exhausted remote attempts (103).
    At `271a2ed`, worker selection succeeded but the disk reservation refused job `30158497307951175`
    before Cargo started. Exit 120 acknowledged, source and pair released.
    At `6b8a58b`, RCH refused both attempts at admission before Cargo started. The selected worker
    reported 63 and 62 GiB free against 74 and 78 GiB required with active reservations.
- [x] Pass the [eight receipt tests](../docs/delivery/artifacts/c8853f3fd339adddf54d5c79cb670abf092efa4abec3b23d6a9b1edbe2efc66c) and
  [11 bootstrap steps](../docs/delivery/artifacts/1d3f6cf6c53d15fb5fcbbbd39f3053c4bcaec474bce0d05c25e849996aa53bc4) with synthetic tokens at `8e39322`.
  Registrar self-tests passed 31/31, Week-1 passed 106/106 and repository Python passed 225/225.
- [x] Close the offline bead. Check 871 issues and all 340 artifact hashes. Notify both peers.
- [x] Pass the [18 static checks](../docs/delivery/artifacts/106667d6c586ca3976da667f01cf3b881a50d97347fc26ed440f19d93465d94a)
  on `f378fe8` with its own Git history and Beads file. RCH `30155592936990057` exited 0,
  acknowledged with source, pair and staging released. All 227 closure checks and 71 verb rows passed.
  - [x] Allow time for Cargo metadata. Scope Git trust to the verb probe's private temporary directory
    for that process on the shared Mac volume. No global changes. Keep dsr qualification separate.
  RCH exhausted three disk reservations on `8e39322`, last job `30155592936989646`.
  Job `30155592936989805` on `f378fe8` also stopped before Cargo. Both exits 120 acknowledged.

## Obtain the first terms pin for an approved release (ff-wp-03-bmd.15)

- [x] Check robot rankings, the host list and BD-115. Claim the offline work and coordinate files.
- [x] Reproduce two loopback requests and a successful bootstrap export with no approval on `6aa9477`.
- [x] Require one recorded review before capture, terms observation and bootstrap export.
  - [x] Hold a draft, duplicate decision, missing rationale and withdrawn review. Preserve offline diagnosis.
  - [x] Reject invalid dates and URLs before contacting a publisher. Check current tier at export.
- [x] Observe a single release's terms with no manifest, using the existing mirror role, identity and curl pin.
  - [x] Fetch only the selected endpoint. Keep headers and body in custody. Verify the hashes and time bounds.
  - [x] Refuse transport failures, undeclared redirects, bad pins, empty bodies and mixed modes.
  - [x] Reject duplicate curl pins and check the binary digest before invoking even the version command.
  - [x] Prove observations alone cannot change status, receipts, bootstrap inputs or release history.
- [x] Activate synthetic rows with the observed digest. Re-fetch and reproduce the frozen forecasts and archive.
  Change terms and verify both the hold and the original receipt in the stored history.
- [x] Document the operator sequence at `07a525c`. Pass the [106 Week-1 tests](../docs/delivery/artifacts/e631dac8862758f07e2f6454fcdda1d3f941f7a4fc41cf1993c99fcb75cdca17)
  and [14 capture steps](../docs/delivery/artifacts/ff1b55bea583078562bbc96bef4857ec4c9d241c243d438ee669bc01ce569da2).
  All 11 bootstrap steps passed. Ten bindings agreed before and after retry. Reversing the release order
  preserved the bootstrap bytes. All 217 repository Python tests passed again on `07a525c`.
- [x] Close the offline work, tell peers, check all 338 artifact hashes and rerun the tracker check on 870 issues.
- [ ] **BD-115** still needs the real selection, approval, mirror account, contacts, terms, curl pin and capture.
  The default roster still exits 8 with no active rows. The real observation command refused this account with 330/7.

## How much must clear to earn a target after financing? (ff-wp-06-fyq.31)

- [x] Recheck `bv`, ready work, host registration, `ff-wp-07-i05.41` admission and both prior shift decisions.
- [x] Claim the collection and financing work and coordinate shared files with the other agents.
- [x] Find the least total payment under the buyer limits, invoice eligibility and signed shift costs.
  - [x] Compare cash alone with one facility at a time. Keep the fee in cash and the draw within the line.
  - [x] Require all new debt paid by maturity. Test every single-mill delay on unchanged routes when requested.
  - [x] Check cents around a repayment or target boundary and reproduce the winning allocation from the tickets.
- [x] Show the proposed receipts, draw, fees, contribution and routes separately from today's plan.
  - [x] Keep current dispatch, exit status and CSV exports safe when only the conditional plan can ship.
  - [x] Handle locked credit shortfalls, unavailable plans, cash ties, existing earnings and zero collections.
  - [x] Reuse today's decision if it already qualifies. Show what fails one cent below a proposed payment.
- [x] Check all 153 buyer splits from zero to 16 cents against all assignments in the three-load market.
- [x] Reapply both proposed payments and one cent less to copies of South80. Test interest of 70.5 cents.
- [x] Run the README example and all 27 next-load tests. Check the $5,175 goal with and without a delay.
- [x] Rerun full discovery on `a208375`. All 217 passed. Retain the [27 next-load tests](../docs/delivery/artifacts/30ec55f34903f9906ba089418667289eace672fb7e482df3fd3557ad1fa921c3)
  and the [South80 result](../docs/delivery/artifacts/f096450ecd890744141c6b44ed8e251a27b57329ce1e42f1ca82af56514a5210). Close **ff-wp-06-fyq.31**.
- [x] Compare the minimum with 13,440 ordinary financed decisions across 32 more small markets.
  All 768 target comparisons matched, including 264 out of reach.
- [x] Check the native replay separately. RCH found no eligible worker during this pass.
  The later direct run on **ff-wp-07-i05.41** passed at `201ac9b`.

## Which old invoices could pay for better next loads?

- [x] Recheck the graph, host roles and M1 and capture prerequisites. Resume **ff-wp-07-i05.41** below.
- [x] Claim **ff-wp-06-fyq.30**. Trace ticket reconciliation, receipts, gross exposure, purchase costs and routing.
- [x] Search whole-load alternatives against cash and each buyer's credit after its own eligible collections.
  - [x] Exclude disputed, held, future, under-review and pending amounts. Keep unbilled delivery reserves.
  - [x] Cover existing over-limit balances before new gross. Allocate mandatory amounts before pooled cash.
  - [x] Reprice each threshold, retain the present dispatch and separate conditional routes from CSV dispatch.
- [x] Show the first and peak alternatives, costs, gains, invoice parts, routes and unavailable cases in the CLI.
- [x] Enumerate small markets independently. Check shared buyers, locked shortfalls, cents, ties and order.
- [x] Apply all 14 proposed receipts to copied sheets. Replay the optimum and check one cent less at each.
- [x] Document the [14 alternatives](../docs/delivery/artifacts/c01d88c417ab49593e97da0ec9cc2ccabc26c26686ba56f773fb5b898a5f5bdc) for the $3,000 example.
  The first needs $412.84. At the peak, PineCo credit requires $1,207.21 even though cash needs only $1,132.94.
- [x] Pass [209 tests](../docs/delivery/artifacts/4f5a8ff1074eb1d58977eb24458965be24e69cd184806add056890633351217d) on `86652dc`, including all 22 next-load cases. Close **ff-wp-06-fyq.30** for simulated collections only.
- [x] Cross-check 64 more four-load markets against enumerated payments and routes. The separate sweep
  on `00df8cb` matched 319 plans. Of 33 markets with a shortfall on locked loads, eight had no solution.

## Bind CI to the admitted candidate (ff-bd-021-6mo, IcySpire)

- [x] Check the ready queue, robot plan, triage and impact. BD-021 is the last prerequisite of BD-029.
- [x] Confirm the missing build role, claim the existing issue and coordinate the CI files with peers.
- [x] Refuse an invalid host or dirty tree before the canonical build. Test the real CLI with unavailable Cargo.
- [x] Compare the original commit, tree and files after the build and before writing either copy of the receipt.
- [x] Exercise an empty commit, changed tree, concealed edit and replacement of the ignored executable.
- [x] Retain the [43 unit and two CLI passes](../docs/delivery/artifacts/1344dfaaab5af6bb7a7486aad5702588bf7376ea96d29781a02ed28e816f5ce8)
  from RCH job `30155592936989115` on the three Rust changes over `a979515`. Terminal exit 0 acknowledged,
  sources, worker pair and staging released. Ordinary failing steps still run to completion.
- [ ] Run the full ordered fixture with `bash e2e/xtask_ci.sh`, including a successful canonical build and planted failures.
- [ ] Compare dsr receipts on a single candidate once the owner registers a build host. Keep BD-029 dependent.

## Exercise the two M0 handoffs before the first live Week-1 close

- [x] **ff-wp-10-o5t.14** Bind the private computation to the wedge decision.
  - [x] Trace the existing query, the arithmetic API, both pending rules and the gate writer boundary.
  - [x] Check the selected release cut, issue order, source, vintage, terms, CAS, query, tool and both receipts.
  - [x] Validate typed county membership and visit consistency before counting. Keep identifiers in ingest.
  - [x] Derive every subtotal, issue share, scope and provenance from the same evidence.
  - [x] Exercise the real Rust evaluator with synthetic inputs while leaving live writes disabled.
    The [47 results](../docs/delivery/artifacts/54695b68b6494a63474c4905918bd33d15ba563423264511d44d2e4bd435ed17) matched after dropping only timestamps. The first run used hz3 for both stages. The second used vmi1167313 and vmi1149989.
- [x] **ff-wp-10-o5t.15** Challenge the handoff independently after .14.
  - [x] Hand-count support and match every issue to a separate manifest. Rotate pins at equal counts.
  - [x] Check three equivalent histories, invalid joins, all fallbacks, store inventories and log completeness.
    A [separate checker](../docs/delivery/artifacts/d9e6907e0b8b2f8d48a14bdbcf0edd556807dce7450b49f387f16bcb088c0ae0) by the same author caught 62/62 mutations. It also verified the 15 SQLite histograms with `--scratch`.
- [x] **ff-wp-03-bmd.12** Recover the original deadline for the fact check and wedge.
  - [x] Verify identity, authority head, sub-exit, event order and calendar in an isolated fixture.
  - [x] Derive due and elapsed intervals. Keep science, missing proof, ambiguity and lateness separate.
  - [x] Exercise persistence, competing claims, failures, retries, corrections and rollback in [25 steps](../docs/delivery/artifacts/efefa4209ac0f7eb7498b578c1860f43dc515334b3f88a3457f7eca2926309bc).
- [x] **ff-wp-03-bmd.13** Replay the timeline outside the driver after .12.
  - [x] Restart from read-only history and compare exact bounds, head, event count and unchanged stores.
  - [x] Challenge step order, duplicates, missing evidence and seeded errors. [Caught 18/18](../docs/delivery/artifacts/273f774fe97bbf30a6fae11f50463510e63fedd94280793a74867c9279a21e3c).
- [x] Revisit **ff-wp-03-bmd.10** with the [Python-to-Rust runtime test](../docs/delivery/artifacts/550b913089551b7fb5480148c9e60a514b90eb44200aad9486e158c233bf12c4) on RCH.
- [x] **ff-wp-03-bmd.11** Import the staged snapshots into a scratch forecast registry and replay the original cut.
  - [x] Rebuild both orders on loopback and reconcile the retained nine releases, six streams and eight distinct staged content hashes.
  - [x] Exercise missing bindings and equal-byte substitutions, preserving the original reader and ledger resolver.
  - [x] Verify two native imports, witness isolation, damaged bytes, stale terms and the two information sets on RCH.
    Both [registry runs](../docs/delivery/artifacts/216d497a99269f290a3b3382af0d9d947d7a752d0031e646f76d215f687e844a) kept the January cut and returned ambiguity for the two identical Washington payloads. The [18 checks](../docs/delivery/artifacts/92e4edc1e6d337327f6db3f21ab8ea40676820a03d339d9e52c6a5b60f7c5b0f) reproduced across two loopback runs.
- [x] **ff-wp-07-i05.41** Run the existing locked Sim repricing test at the unchanged accounting pin.
  - [x] Locate the retained two- and three-stage examples, prior sale proof and buyer audit in `e2e/check_verified_cut.py`.
  - [x] Reproduce a swap of two 163,800-cent receipts between P and Q that kept the aggregate balance unchanged.
  - [x] Reconstruct posting order from sale order, scheduled day, selected advances and the remaining schedule.
  - [x] Check per-invoice allocations at all ten cuts across four retained exports. Refuse swapped sales, receipts
    and settlements, including a bad settlement later than the requested cut. These three controls all failed before the fix.
  - [x] Pass the 12 next-cut Python tests, including the ordinary same-day order and an undated delivery.
  - [x] Reproduce a receipt crossing the recorded advance cutoff and an empty entry ID. Bind the cutoff,
    posting IDs and certificates to their sequence. Compare each load with the same original bytes audited
    for the sale, including transfers of a tonne between invoices at the same mill.
  - [x] Pass all [15 next-cut tests](../docs/delivery/artifacts/c4a0ed84509a880c825952386ce7ad9c5997114af185edee1cdb4192598eb9fb) including the four archived handoffs and the new negative cases.
    Full Python discovery passed 212 tests on `00df8cb`.
  - [x] Check RCH admission. Job `30155592936989233` stopped during the initial disk scan on `00df8cb`. Job `30155592936989413`
    on `6aa9477` could not reserve disk space. Both exited 120 before the test, acknowledged with source and pair released.
  - [x] Follow the admitted `94f84b6` job `30155592936989551` through the 32m10s xtask build into the
    simulation build. The session ended at two hours without a verdict. Recover the same wrapper, verify
    terminal exit 255 and confirm acknowledgement, source and pair release. Zero repricing rows returned.
  - [x] Try the direct replay with the same accounting code at `f378fe8`. RCH job `30155592936990039`
    exited 1 in 789 ms, acknowledged. The wrapper returned 103. No test rows were available.
  - [x] Reconcile the three balances, changed bid, mill closure, joint minimum and nine wrong-proof controls.
    See the [direct replay](../docs/delivery/artifacts/e0be88f48315070c056ce531b49c2cb9aa89f1e888ede213668841bc9793d618) at the original FA pin.
- [x] **ff-wp-03-bmd.14** Restore the two execution boundaries found by the static checks.
  - [x] Reproduce all six capability refusals at `4d92ee4`. Move file and argument reads to the T gate driver.
  - [x] Keep subprocess creation inside private mirror tests. Retain both loops, real CAS staging and stale-status detection.
  - [x] Check the old and new test names and reject duplicate, unrelated or ignored runs.
  - [x] Run the unchanged 18 static checks against `2cd346d` with its Git history and matching tracker.
    All 221 closures passed, including the six historical gate records.
  - [x] Replay the same 40 wedge inputs. Each output byte matched the run at `7b6228a`.
  - [x] Check the moved loopback on RCH and compare the roster, ten refusals, nine snapshots and bootstrap inputs.
  - [x] Retain the [outputs and command](../docs/delivery/artifacts/6070df8c2349d3e49f61a3db441335def97eed5c8bc742c8cc1853c3dcd17d1f) and reconcile the tracker after verification.
- [x] Retain all six completed handoffs and replays. Rehash the 195 distinct artifacts cited by 215 output closures.
- [x] Verify the 624 original plan rows and check for cycles and unclaimed ready work.
- [x] Pass all 205 repository Python tests, 97 Week-1 tests and ten planning inventory tests.
- [x] Run the 30 wedge unit tests on RCH. Build `30155592936988653` passed all 30 with 212 filtered
  on the verifier overlay at `2727eb9`. The layer-T batch reader was tested separately at `2cd346d`.
- [x] Check the local mirrors and all 196 distinct files named by 216 output closures after the seventh close.
- [ ] Live BD-114, BD-179, BD-270 and BD-331 require their own inputs and decisions.

## Choose the next loads and a way to pay for them

- [x] **ff-wp-06-fyq.29** Compare dated offers with available cash under the same delivery constraints.
  - [x] Read the existing facility and installment sheets and reserve commission once.
  - [x] Check repayment from new receipts through maturity for each candidate assignment.
  - [x] Select a plan after fees and interest, prefer cash on ties and preserve mandatory work.
  - [x] Show schedules and failures and export only the winning feasible dispatch.
  - [x] Reprice each mill paying one day late with the winning facility and routes fixed.
  - [x] Find a single dispatch that clears even when any one mill pays one day late.
  - [x] Test a switch to a faster mill, late and partial receipts, offer limits and exact ties.
  - [x] Independently price complete small markets, run regressions and retain the outputs.
  - [x] Recheck the Beads graph, hashes, original rows, tested paths and branch mirrors.

At `a61205a` the [scheduled plan](../docs/delivery/artifacts/04f557e4069eab2872f976428117763e1e8096d2bac2b1edf83f6cd74cbd9c57) shows a $505.35 maturity shortfall if Valley pays a day late.
The [alternative covering a delay](../docs/delivery/artifacts/a387590dcade8b1be2d7a2201b994c50a2d218fa99f276b642c2144ce9522ab5) and [dispatch](../docs/delivery/artifacts/4544b4603e8b8ddc2595f7e11e5801e6eca82e2ba5fbeeb0af369568b34cad45) leave at least $638.07 more than cash with any one mill a day late.
The [full Python suite](../docs/delivery/artifacts/172e8ab335e4b423b46e2896be8b973127de528e5b0d582b49c6198d5fca678f) passed 189/189 and [Python 3.9](../docs/delivery/artifacts/00ee3ca5456697e6ae5dbd3108f05104aa00cd41eb2d01337fa0762ec0b33618) passed 18/18. All 62 earlier outputs matched.
Replayed 65 thresholds at 129 budgets and checked full repayment under the delay requirement at 20 budgets.
Supplied Sim inputs only. No lender approval, actual payments, longer delays, default or release qualification verified.

## Choose the next profitable loads on signed timber

- [x] Check the live queue, mandatory dispatch assumptions and the gap between past job results and future work.
- [x] **ff-wp-06-fyq.27** Choose which new loads to cut and route under a cash limit.
  - [x] Map each prospective load to a signed tract and reuse reconciled gross buyer exposure.
  - [x] Price new scale above existing guarantees, prior mill setup, direct charges and locks.
  - [x] Optimize deferrals and routes against the best subset keeping current destinations.
  - [x] Export shipped and held loads and explain an infeasible commitment without partial instructions.
  - [x] Cross-check exhaustive small markets, replay new tickets through settlement and retain results.
- [x] **ff-wp-06-fyq.28** Calculate the useful increments of working capital.
  - [x] Find each least spend that improves the attainable return, including break-even or no recovery.
  - [x] Compare the next improvement and peak with the current budget and a fee after collections.
  - [x] Export attainable thresholds and their routes separately from the live budget decision.
  - [x] Retry cent boundaries and check the whole curve against direct enumeration.
  - [x] Retain results and compare earlier public outputs with the final source.
- [x] Check task history, graph, evidence hashes, source and local branch mirrors.

At `a313257` the [cash plan](../docs/delivery/artifacts/2ff755e7c1066e6a3f46dc7ba8ec4be6d301773d9223891d117d9ccc9bf5a096) and [dispatch](../docs/delivery/artifacts/172f60de1758ea714f177826a2b61d753359ec39bbd3cb10c2cdff4424efb613) add $767.93 over the best affordable subset keeping the proposed mills.
At `55f2266` the [funding comparison](../docs/delivery/artifacts/4cd4da384b92cd978ac9e6aa951687f314d815a932885b3fa055767e6d2c620c) and [65 attainable spending levels](../docs/delivery/artifacts/b9578ae59ef9cca5e14012a18f04c317b936f335607d7690da9cd3808680e4f7) show that an extra $413.51 adds $184.49 under full collection.
The [full suite](../docs/delivery/artifacts/c78fb1bc391d4a2f7843285d9f84555c2428392e6a4dc6f11941cfcd958e3355) passed 184/184 and [Python 3.9](../docs/delivery/artifacts/1979c21916289040fb930a8587f0adc5527d707f4bb05d485760c6592d8afb1e) passed 13/13. All 59 earlier command outputs matched. Supplied Sim terms only. No field, lender or release verification.

## Follow purchased timber through settlement and job earnings

- [x] Recheck the Beads queue and trace the missing purchase charge from signed terms to accepted scale and cash.
- [x] **ff-wp-06-fyq.25** Reconcile what each landowner has earned against checks in flight.
  - [x] Validate unique signed contracts, accepted ticket origins and owner-specific payment history.
  - [x] Combine accepted quantities by product across mills and apply each fixed price or guarantee once.
  - [x] Separate pending, cleared, returned, uncommitted balances and excess by tract.
  - [x] Ship the statement and CSV, test cutoff dates, offsets and fractional amounts, and replay negotiated terms.
  - [x] Retain public results and arithmetic checks with their limits.
- [x] **ff-wp-06-fyq.26** Calculate job margin and cash coverage after timber purchases.
  - [x] Match gross, commission, logging and haul by accepted ticket and isolate shared mill setup.
  - [x] Reconcile every tract to the sale after purchases, including signed cuts with no loads.
  - [x] Include payment exposure once, retarget eligible collections and retain invoice and cost holds.
  - [x] Test the loss, export, cash boundary and rejection paths on the public command.
  - [x] Replay earlier reports and retain full regression evidence.
- [x] Verify task closures, graph, hashes, unchanged earlier Beads, tested source and local mirrors.

At `1ab09ba` the [owner statement](../docs/delivery/artifacts/65567002839f1f77758859ca7ca68f66ab4ab69e6fcf0b7c41577856938b64d7) and [tract balances](../docs/delivery/artifacts/a66287c5623ebd62f73fef3c30404c3d5475dd455e9c3449b328a0a976ad13da) expose a $250.93 excess hidden by the combined checks.
At `beafc53` the [job report](../docs/delivery/artifacts/99c31cec31d471a5c2ab980666800b44d020360486605fda868eb39fc5f67af2) and [tract breakdown](../docs/delivery/artifacts/72cacf13d6dc45200ec6f2a4f8c80645a41c24e4cc078577bba24bf3e26d02f4) show a $170.26 loss after purchase and $13,549.20
uncovered by usable receipts. These supplied examples cannot verify scale, payment or due dates.
[Python 3.15](../docs/delivery/artifacts/30fc9a4fe6e7d49b75b1abe4f5d4d5428a509c4aafb7098fc6bf66fb5ae2c487) passed 171/171 and [the focused Python 3.9 checks](../docs/delivery/artifacts/e1dd179bf0531334db46522a01aa1d5d82ce7e3ad434e0c1d3f561d33932e4c3) passed 11/11.

## Negotiate a timber purchase that shares volume risk

- [x] Recheck current Beads, the closure example and the fixed-price restriction in the buyer calculation.
- [x] **ff-wp-06-fyq.22** Compare pay-as-cut offers with buying at fixed asks.
  - [x] Validate complete per-product prices, units, common tract minimum and bounded search size.
  - [x] Extend quantities in cents and fund one payment per tract before mill receipts.
  - [x] Select terms before volumes and closures across whole and sorted purchases, loans and passing.
  - [x] Report seller and buyer outcomes, reconcile each route sheet and document the example.
  - [x] Cross-check with a separate decimal ledger and retain tests and operator reports.
- [x] **ff-wp-06-fyq.23** Calculate the bargaining range on each guaranteed minimum.
  - [x] Find the first cent that matches expected fixed seller receipts.
  - [x] Reprice each buyer opportunity against every alternative without that per-unit agreement.
  - [x] Retry the next cent, identify binding constraints and export ranges or gaps.
  - [x] Check every affordable cent in small portfolios and replay full-sized decisions.
  - [x] Retain representative quotes, regressions and documented limits.
- [x] **ff-wp-06-fyq.24** Try a higher rate on one product when no guarantee alone works.
  - [x] Hold the guarantee at the original buyer limit and find the first rate cent matching the seller mean.
  - [x] Test each product separately against all partners, fixed asks, loans and required reroutes.
  - [x] Rank only funded results, show the change in downside and label rejected offers.
  - [x] Export the preferred terms, verify independent repricing and retry the previous cent.
  - [x] Retain full-suite results and the zero-loss example, including refusal when rates cannot help.
- [x] Check earlier report bytes, Bead integrity, artifact hashes, tested source and local mirrors.

At `d8e0623` the [submitted purchase](../docs/delivery/artifacts/b5c3f723ffca147003c5bc99b702211567df3b7c0b09ead198e8bcc5c026fd1c) and [route sheet](../docs/delivery/artifacts/a2cc8357bc4313588f88007ba9b23b2ed30093af15629d5063e478add8e5db2d) show how the payment follows the cut.
At `5753d81` the [guarantee range](../docs/delivery/artifacts/34c5eeae4942e0fc3b7b751800454d1a284bd83811f90e86e2704ea5caf9d585) reaches the buyer's loss limit at $101,522.
At `3846377` the [zero-loss counteroffers](../docs/delivery/artifacts/50b8ac283ebbd54fd80a2e369e079f08faca08ca612c9cc52be08799ab1a5640) and [negotiation sheet](../docs/delivery/artifacts/3fcb6de20c128ce8bea13787ff3c8b47879cbbf263542e81702d8c6ebea9a561) give the buyer $9,018.50 more
in modeled mean profit than Hill. The seller still risks $22,478 against the fixed ask.
The [fixed pair](../docs/delivery/artifacts/671f96c4814a5c4247cf5a431d6ec255a15d3819ffb1270059afba410b8914c2) wins without closure protection.
[Python 3.15](../docs/delivery/artifacts/7d29c44892e06b5ddd5d3ab389c2f1c1b8eea8c943a1b66760e7cb47bb6725ec) passed 160/160 and the [Python 3.9 portfolio suite](../docs/delivery/artifacts/c00d4e6cc17abf47e6d5bb2a2224a52555653d6aae801208fe5e243cd1c52d5d) passed 56/56.
The examples use supplied terms. Field confirmation and operating approval remain open.

## Price product sorting before buying timber

- [x] Check current Beads and the gap between a pre-purchase decision and truck dispatch.
- [x] **ff-wp-06-fyq.20** Find the value of product-specific outlets.
  - [x] Validate specialty bids, capacities, dates and units alongside existing delivered terms.
  - [x] Choose routes before volumes. Charge asks and days once and pool the correctly rounded contracts.
  - [x] Compare with unsplit purchases. Check lost mills, ceilings and quota changes on real outlet IDs.
  - [x] Reprice complete alternatives independently, including timing, allocation and malformed inputs.
  - [x] Document a public decision and retain CLI and test evidence.
- [x] **ff-wp-06-fyq.21** Negotiate the price of sorting.
  - [x] Compare the quoted cash fee with whole-tract alternatives and enforce the loss and loan limits.
  - [x] Find and retry the last improving cent and first refusal across purchases and loans.
  - [x] Export a grade and volume sheet for the selected routes, with closure plans separated.
  - [x] Verify fee, routing, conservation and decline decisions with direct calculations.
  - [x] Replay earlier reports and retain full tests and public examples.
- [x] Verify tracker, hashes, committed source and branch state.

At `3b3faf0`, the [seven routing checks](../docs/delivery/artifacts/a94d29fcbd26f1efcd62740c4e284c5163646a933ce59944ffbf52225a9edd4f) cover [separate destinations](../docs/delivery/artifacts/447a9012d2f5f66e4baa5638ac1c32c78db1068a387db0fde5369da629a7ace9),
[single-mill closures](../docs/delivery/artifacts/eacfa496eb608e70184e63677a53d10969a4535860a6f686147d446312b15625) and [revised bid ceilings](../docs/delivery/artifacts/df324038ee7ac60ea4125cb3816226076deb07802c8d07c1165e91c1b3cf3f72). Before extra sorting charges,
the normal mean gain is $35,567.91. The [$10,000 contract](../docs/delivery/artifacts/bbd9fdee6ad39a483612d236500ada4cb9b9eee28bb994338c66c1e3d76b18fe) at `cf85274` leaves
a $25,549.14 gain after financing. The [covered alternative](../docs/delivery/artifacts/1f25adcee590311f76493ca963a1e701556d6310cad3aa1b97e7eb3008d930ca) gains $14,600.25.
The [route sheet](../docs/delivery/artifacts/554ee354e48d5321893ea177986bddfd974d015707cfcf86adcfc341972df2f9) reconciles each case separately. The [$34,700.01 offer](../docs/delivery/artifacts/06ec8517281bf3e203ef336774e623c754d9dd4fa0b4b29ab37d33e7a8feb547)
forces a more expensive loan and loses to one mill per tract.

The [143-test suite](../docs/delivery/artifacts/8637a05d64a1f66d733eaa69eb353b2e2b95125aac1afb9c2e6cc094786cd23f) and [39 portfolio tests on Python 3.9](../docs/delivery/artifacts/545560e151d833ddb63bc62f5bcc672006d2b61777bdf96e8e3e9b459ecccdd9) passed.
All 37 earlier reports matched. The tracker check found zero problems and no
unclaimed ready task. Supplied Sim cases only. No field data, commercial offer,
permission to split contracts or independent review was verified.

## Verify contractor bills and cash from delivered wood

- [x] Check the active queue, existing ticket and payment checks and the remaining cost gap.
- [x] **ff-wp-06-fyq.18** Check logging and haul bills before paying.
  - [x] Reuse accepted deliveries. Validate bill control totals, sale, service, units, dates and line identity.
  - [x] Reprice each service once. Group repeats across vendors, hold affected bills and separate missing work.
  - [x] Show ticket references, amounts and reasons in text, JSON and a prioritized exception sheet.
  - [x] Check a balanced but incorrect batch, corrections, date changes, rounding and invalid rows.
  - [x] Retain public output and focused test evidence.
- [x] **ff-wp-06-fyq.19** Explain the contribution and cash from each mill.
  - [x] Connect reviewed buyer invoices and cleared applications to accepted tickets and contractor bills.
  - [x] Reconcile commissions, setup, logging and haul to each mill and the whole cut.
  - [x] Reserve ticket costs and disputed claims once. Separate receipts under review from clean funds.
  - [x] Export mill results and check returns, overdue bills, corrections, losses and rounding.
  - [x] Replay earlier commands and retain regression and public example evidence.
- [x] Verify the Beads graph, retained hashes, commits and branch tips.

At `d454179`, the [contractor audit](../docs/delivery/artifacts/ae044c78cebccdb207c6d6b88ba2628aa5957f8614f8b597df50ca7b9122bcf4) and [ticket exception sheet](../docs/delivery/artifacts/74460c31634dee625cf582386e117613ffd3ece2f4fb9779292333558b73f757)
explain how two $7,364.78 totals can hide $450 of excess or unsupported claims.
The [13 focused checks](../docs/delivery/artifacts/f0d6fa494b49eac4e8e61de538e98ee07818f38ce1368fa7081cb8f7b23e114c) include a corrected batch and cutoff changes.

At `813e66c`, the [cash comparison](../docs/delivery/artifacts/15c4f1801dd2bd7eb25273e929f2730fa20d699ec072022484e6d4cabe56b307) and [mill totals](../docs/delivery/artifacts/64313622521c1fa6b7a4d60f7ef710fa332df3b3c427a07d5292ce33e05ed1b3) show a $5,397.34
gap after reserving operating costs. Correcting both sets of bills in a test copy
leaves $2,197.34 to collect. The [132-test suite](../docs/delivery/artifacts/1f78a6b52a1ae139a609c6e85def4fc9cb8f01de05a7c1c21ce5519d001423ed) and
[19 checks on Python 3.9](../docs/delivery/artifacts/be06f384d0a36375668a501b814f644504783cc6cb94b3f15f959f56d6c7514d) passed. All 32 earlier CLI reports matched.
The tracker check found zero problems and no new unclaimed task was ready.
These are supplied Sim examples. No vendor, bank or independent review was obtained.

## Keeping purchases viable when a mill closes

- [x] Check the queue, company dependencies, mill quotas and current acquisition decision.
- [x] **ff-wp-06-fyq.15** Select and finance purchases with a backup outlet.
  - [x] Group physical routes by fixed purchases. Keep the facility and fee fixed across disruptions.
  - [x] Check every joint volume, quota, loss and dated repayment before accepting any fallback.
  - [x] Show stranded ordinary deals, foregone profit and actual fallback routes and borrowing.
  - [x] Verify against independent cash flows, closure and credit boundaries and the pass option.
  - [x] Document the public example and retain terminal evidence.
- [x] **ff-wp-06-fyq.16** Price covered offers for negotiation.
  - [x] Reprice primary and backup destinations together against the best covered alternative.
  - [x] Check zero, ties, discounts and the first refused cent across all lenders and partner cuts.
  - [x] Expose the worst covered profit, borrowing and alternate routes in text, JSON and CSV.
  - [x] Recompute small markets cent by cent and replay the full example.
  - [x] Run regressions and compare earlier reports. Retain the commands and outputs.
- [x] **ff-wp-06-fyq.17** Value a package of additional mill capacity.
  - [x] Validate the proposed increases against sale, mill, grade and unit. Leave existing terms intact.
  - [x] Charge cash once before opening the line. Include the fee in all outcomes and backup limits.
  - [x] Reoptimize at the quoted fee, at zero, at the last profitable cent and just above.
  - [x] Show the added volume actually used, any changed financing and the profit effect of paying.
  - [x] Check bounds with direct ledgers, bad inputs, limited cash, ties, and repriced examples.
  - [x] Retain the clean source, public comparisons and regression results.
- [x] Verify hashes, tracker, source revision and branch tips.

At `054b626`, [five closure tests](../docs/delivery/artifacts/ee0706ccc0ecc34da101e5cc9d7558f78468e6fe96316218fc4129e6127316ad) check the [Hill fallback](../docs/delivery/artifacts/710121a325fdf4ff49c0c08d188689453956cdb8d32715fc252d23bde16377f9) and the
[$22,478 Creek loss boundary](../docs/delivery/artifacts/9a28bdd22c600df3bdf25b5e912873ce8f041922b4db4856c5901db1f1756b24). At `868872d`, the [covered prices](../docs/delivery/artifacts/bf6928ca547560500dfec5327382228c105bb29dc279c67b818d199bbf4d0eb9) and
[negotiation CSV](../docs/delivery/artifacts/7eab6955d2677e7ba44def1e834e819879174809c814137ef2c2c1c57334b77d) show why a $2,478 discount helps Creek while Longleaf still needs capacity.

At `b549554`, the [$150 package](../docs/delivery/artifacts/7015b7ca58ae4be29f6c3a85830273f58bbf80fdc7ea07f2893be2ebc142d0e8) adds $51,026.42 of normal mean profit over Hill alone
with single-mill cover. At [$178.39](../docs/delivery/artifacts/6b52797463a9ad663b88ebfa14137b9e21ddceb19a2daa102926e2f8ffcf4b1a) the covered pair fails its loss limit.
The [ordinary fee ceiling](../docs/delivery/artifacts/013b9007ae5cca337fbb1f931c2b25c060adb5698a63d2a62df3601b062fee0c) is $8,981.60 under the less restrictive policy.
The [119-test suite](../docs/delivery/artifacts/c3201e967fbb762800291908a893c700c0b6fc11deb6a0f9f892ddd01520c8ab) and [28 portfolio tests on Python 3.9](../docs/delivery/artifacts/6d4c048c31578d0a5b30d48062e265ea3ee64c6676b1e27a42682cd72f3fde7e) passed.
All 27 prior CLI outputs matched. The B3 tracker check found zero problems. The 26 items
in the suggested work plan are 21 epics and five active tasks. No unclaimed task was ready.
These are supplied Sim inputs. No field result, commercial commitment or independent review was verified.

## Buying timber across competing tracts

- [x] Inspect available Beads, the single-tract calculator and company financing dependencies.
- [x] **ff-wp-06-fyq.13** Select whole standing cuts under common limits.
  - [x] Read the ask and crew manifest, existing sale folders, joint cases, mill limits and one credit menu.
  - [x] Check cash before receipts, pool installments after commission, charge the line once and test maturity.
  - [x] Check crew time, joint volumes by mill and grade and worst-case loss on every fixed choice.
  - [x] Compare with passing, the best single tract and cash-only options. Show plan and cash details.
  - [x] Run independent pricing, input, timing, quota and order checks. Retain CLI and test evidence.
- [x] **ff-wp-06-fyq.14** Calculate competitive prices for each tract.
  - [x] Optimize without the tract and reprice competing bundles, outlets and financing with it.
  - [x] Show the tie or advantage, partners, next-cent blocker, headroom or required discount and no-bid cases.
  - [x] Export individual negotiation limits and explain why they cannot all be spent together.
  - [x] Reprice all pennies on independent small inputs and replay each full-sized limit.
  - [x] Verify earlier outputs, run the full suite and retain the revision and evidence.
- [x] Check the tracker, hashes, final commands, branch tips and outstanding work.

At `ea3a2ff`, [seven portfolio tests](../docs/delivery/artifacts/ef620bb49075beedb25ff28ea809863ef6a24867778b16e801c3c655688df96b) cover
the [80-day purchase](../docs/delivery/artifacts/e426aa390479a5e4021669107f8b2ab366860057f5cd248f6d9ec9b8bb1e8369) and the [76-day alternative](../docs/delivery/artifacts/7c4c5ccc179e02fe6d763e3726d4e3a6f56dda1169422f7fd1ddde2a1130c05b).
The modeled gain over Longleaf alone is $31,669.20 at the original asks.
At `a8c2bc1`, the [walk-away prices](../docs/delivery/artifacts/02517b31a1a2ff623b7821baf36de14aa9d628e4c829271234cc9e3c46c0ca00) and [negotiation CSV](../docs/delivery/artifacts/2975c8f9633c05f4932f2c85e35193d27ed7e695021c6063323786504e0da512)
put Longleaf at $135,557.56 with the other asks fixed. Individual price increases compete for
the same budget. The [104-test suite](../docs/delivery/artifacts/6d1d10f5ca7bda4810fc94db11b060caafeb4feeafbd8f97e294dc9e873574f8) and [13 tests on Python 3.9](../docs/delivery/artifacts/eda8ce76064ba0cb0ce524d68775545309ab2ca4b124dba9015052bfdb9c62c0)
passed. Twenty-one earlier outputs matched. Solo verification of supplied Sim cases only.
No field volumes, financing approval, commercial bids or actual profits were verified.

## Finding missing timber revenue before the next sale

- [x] Check current readiness, the prior handoff and field and company dependencies.
- [x] **ff-wp-06-fyq.11** Reconcile delivered wood with billing and receipts across mills.
  - [x] Validate mill-local ticket IDs, issue chronology, units, gross detail and invoice totals.
  - [x] Reprice each delivery through the existing contract calculator and separate missing, short, excess and unknown credits.
  - [x] Keep unverified bills out of collection calls and show receipts, disputes and holdbacks separately.
  - [x] Export a prioritized correction sheet and screened collection list with dates and identifiers.
  - [x] Check alternate dates, changed data, malformed books, price arithmetic, corrections and retained output.
- [x] **ff-wp-06-fyq.12** Route the next trucks under conservative buyer limits.
  - [x] Reserve gross positive gaps per buyer and prevent negative adjustments from financing a shipment.
  - [x] Exclude held invoices and their pending splits from what-if collections.
  - [x] Price pending funds separately and allocate any remaining gap to eligible invoice parts, oldest first.
  - [x] Verify the same balance as a ticket becomes billed, clears, and is returned.
  - [x] Compare all eligible assignments and check the dispatch export on both sides of the change.
  - [x] Document results, run integrated tests and check historical command output.
- [x] Verify exact artifacts, B3, dependencies and branch tips.

At `3101d95`, [six tests](../docs/delivery/artifacts/0cc5a6f575a8b1dd85ee77f5b52c02622d2e5ed4e0f42c35185dfbcf0fa35726) check the [ticket corrections](../docs/delivery/artifacts/2d354f98bea4768c16d513535a7edfe36c9ae5b9f289feca77ceac1f58ac1939)
and the [screened follow-up queue](../docs/delivery/artifacts/267fe6a45203c1cb7077bba9649b68a543258caa62f3818347262ac8295fea24). At `ffeec48`, the
[book and ticket report](../docs/delivery/artifacts/dccabd10ef970a7e56feb0fa6af523521e8e24adaeec3757aa62452d7fddeffb) separates $3,128 for review from amounts due.
The [current routes](../docs/delivery/artifacts/e78e39df6f5b88d30747099b3f4e0c780340e94eaad744443e2438e175c86967) net $8,334.96. The [collection alternatives](../docs/delivery/artifacts/0762d4abfa697b9a192f889b65bb826954a9d2b6dcf5f28f000a7950589397a8)
show the $445.84 gain if B-2 clears and another $392 if the eligible balances on R-1 and R-2 clear as modeled.
The [91-test suite](../docs/delivery/artifacts/799037cf4d0c4e63f667bfc40564b557644a76f0d9922c145bf2bca20f51a367) and [30 tests on Python 3.9](../docs/delivery/artifacts/ae8e4120752cafb010427f5f2a235435e00331dccd3e5e1756ac86f249bbe942) passed.
Solo Sim verification. The reserve is a conservative assumption. Field completeness and actual recovery remain unverified.

## Collecting overdue sales before the next dispatch

- [x] Check the ready queue and keep the existing company admission requirements intact.
- [x] **ff-wp-06-fyq.9** Reconcile overdue collections.
  - [x] Validate exact buyer, bid, invoice, deposit and allocation identities and dates.
  - [x] Apply only allocated clearances. Test partial payments, split deposits, returns and unapplied cash.
  - [x] Separate disputes and holdbacks, calculate due dates and aggregate exposure across affiliated mills.
  - [x] Export the invoice queue and verify changed cutoffs and invalid data.
  - [x] Document the operator example and retain fresh command output.
- [x] **ff-wp-06-fyq.10** Connect open invoices to the next batch.
  - [x] Enforce buyer limits on gross new exposure, including locked trucks, split destinations and shared limits.
  - [x] Optimize the credit-feasible plan, then price a separate collection from each buyer to the penny.
  - [x] Keep proposed collections out of current cash and withhold partial plans and unsupported profit deltas.
  - [x] Verify against exhaustive small markets and a dated before-and-after dispatch.
  - [x] Document the decision, recheck prior workflows and retain evidence.
- [x] Verify the final suite, tracker, artifact contents and branch tips.

At `b1a1a4f`, [six tests](../docs/delivery/artifacts/a459291956e9fc38c9274ad88b553740f934703d5f6b481541e9100d1b0b1130) check the
[balances](../docs/delivery/artifacts/c263f7928367fcb8260f7460bc7aa42c076af1193f31a82c5d06f8e823b692c2) behind the [collection queue](../docs/delivery/artifacts/a378f39b41e17ebf0b604d64855a3320e60ee7668c1fe7ebcfa1a90a5b6af022).
At `6f8d251`, T06 goes to Fork while [B-2 is pending](../docs/delivery/artifacts/cbc0abf83bf186f5770d1560945db3b4b38a512271ade62c5737ab12e71ce783),
to Ridge on [clearance](../docs/delivery/artifacts/66a89f162e366b896bee18277f75386cbc60d7127316a0cbe303530e59305dc7) and back to Fork on
[return](../docs/delivery/artifacts/1b68d5978d8918b52bfc6f70d2295ebb01d81a5b695d4f47a49493544f000040). Clearing $1,369.21 increases modeled delivery margin by $392.
The [78-test suite](../docs/delivery/artifacts/4994415b75ed0037bf2fc9227e339efd5ae61710a76cf1cea6d95b4c6306fb7c) includes exhaustive pricing of 157,464 routes,
a 120-truck shift and an underpayment by one cent. The [17 collections and dispatch tests](../docs/delivery/artifacts/6b83152906070c730eada838a60de89769630ac92da76847eb48c73164081746)
also passed on Python 3.9. Eleven earlier report exports matched byte for byte.
Solo Sim checks only. Real payment status, credit authority and field delivery remain unverified.

## Timber sale financing and purchase price

- [x] Recheck readiness and scope the two cash decisions independently of blocked company and auction gates.
- [x] **ff-wp-06-fyq.7** Compare financed sales with the best cash alternative.
  - [x] Bind local credit offers and full installment schedules to the sale and validate duplicate, missing and conflicting inputs.
  - [x] Charge setup fees, fund outlays and accrue interest on outstanding principal. Reconcile receipts, debt service and owner cash.
  - [x] Require funding in every volume outcome, disclose maturity shortfalls and prevent later receipts from curing earlier defaults.
  - [x] Rank one fixed choice across scenarios, expose downside and solve the break-even fee with liquidity constraints.
  - [x] Exercise boundaries and alternative arithmetic. Verify unchanged prior outputs and retain the executable example.
- [x] **ff-wp-06-fyq.8** Price the standing cut from the buyer's side.
  - [x] Apply a single purchase price to each downstream scenario and evaluate the ask under each funding option.
  - [x] Solve per-facility ceilings under exact expected profit, maximum loss, cash and maturity constraints.
  - [x] Identify the binding next penny, handle zero, ties and no feasible offers, and report negotiation gaps.
  - [x] Check against direct enumeration and replay both sides of price switches. Retain raw outputs and limitations.
- [x] Re-run the Python suite, verify all retained hashes and tracker dependencies, and check branch tips.

At `1ccd7a2`, [seven financing tests](../docs/delivery/artifacts/d44526775a8d2c31d1810b64b72c23b0b5efff71e71e00effcdbb12a9c759fa5)
check [the credit comparison](../docs/delivery/artifacts/6f63e40f5d46cb76d87bc32e1d1d235b56369f5b41423df694634bad6d15f9ba).
The top mean rises $12,910.39 above cash, but the low case loses $26,926 relative to the fixed offer.
At `ed4fbeb`, the [loss constraint](../docs/delivery/artifacts/5154291c18bb98a316b8c192518bc219618742160b988739ec6a29e05247177a)
holds the purchase to $99,457.99. With higher loss tolerance, the
[profit requirement](../docs/delivery/artifacts/2d3aec67b0f8c34bf62c7efdef647e111684ef16236bcf4f50ae30dacc66197b)
binds at $103,752.25. The [61-test suite](../docs/delivery/artifacts/40b0d2bc0ce690ae67f3563b814a0f06bcce5faf426b74a3fea79c1fef392a9c)
and [13 new tests on Python 3.9](../docs/delivery/artifacts/a8d15c859b18ec75d62ecb626a3e1f16ba2ea820a84ab5cff6610051fd6a8125)
passed. Solo verification of supplied Sim cases. No live lender, contract or field earnings were verified.

## Whole-load mill dispatch (ff-wp-06-fyq.6)

- [x] Check open work, market dependencies, existing allocation assumptions and the single-buyer calculator.
- [x] Reuse the supplied delivered rates, accept indivisible loads and require explicit joint and per-product commitments.
- [x] Calculate per-ticket amounts, shared fixed fees, upfront cash and the current plan's feasibility.
- [x] Optimize simultaneous destinations. Minimize disruption on exact net ties and expose infeasible coverage.
- [x] Replan every mill closure and extra slot, accounting for fees and new assignments.
- [x] Produce a decision summary, full JSON and a spreadsheet of destinations.
- [x] Test changed inputs and a bad prior plan, blocked grades, fees, penny rounding, ties and permutations.
- [x] Enumerate all assignments of small markets independently and compare every scenario.
- [x] Keep committed destinations fixed in all scenarios and export the selected contingency without editing the plan.
- [x] Check the constrained solution by enumeration, then replay the handoff on a larger synthetic shift.
- [x] Work a multi-grade example through the documented commands and regression suite.
- [x] Retain raw evidence, check the tracker, and verify source and branch tips.

At `5961106`, [the dispatch](../docs/delivery/artifacts/d140f92501344b5f9380f2c2a378b7986a4f14f61891bd8d887888ccfcdda03b)
and [its export](../docs/delivery/artifacts/cd424a46226a3d963206e1a912dc53cbe97f963c71326e5336a8040cd918b2e6)
agree on $9,172.80 net, $1,406.40 over the original plan. [48 tests](../docs/delivery/artifacts/178d4ee31de7b54dd5570283b365faca8c605fa3cab801616a1d6f65924e466c)
passed, including the 157,464 assignments, 24 smaller markets and the 120-load handoff.
All [12 dispatch tests on Python 3.9](../docs/delivery/artifacts/33fedc39dcdba05a48220d5b12419fbeb027989d525e6500706d3d3b6a34a171)
also passed. Solo verification on synthetic data. Funding, actual truck availability and field results remain outside the calculation.

## From bid to settlement on one timber sale

- [x] Check readiness and isolate two WP-06 tasks from blocked field admissions. Keep the existing contract and custody gates intact.
- [x] **ff-wp-06-fyq.4** Compare competing bids.
  - [x] Build editable sale, volume and rate sheets with explicit sale, product and measurement identity.
  - [x] Reconcile per-case gross, seller fees, logging, haul, cash needed in advance and owner net.
  - [x] Compare exact expectations, the lowest outcome, probability below a target and funding shortfalls.
  - [x] Identify the smallest winning lump price or product rate and check both sides of each switch.
  - [x] Value a further cruise with pooled signals, a fee and a perfect-information upper bound.
  - [x] Exercise changed inputs, invalid schedules, no affordable bids, ties, rounding and repeatability.
  - [x] Document the decision, rerun the operator example and retain the output.
- [x] **ff-wp-06-fyq.5** Check the statement against the same rate sheet.
  - [x] Bind the selected sale and bid to accepted tickets and statement lines.
  - [x] Separate missing and extra rows, quantity, grade, price and arithmetic differences.
  - [x] Reconcile gross shortages, overages and unmatched money without netting away exceptions.
  - [x] Test offsetting errors, mixed units, duplicate tickets, empty statements and a corrected replay.
  - [x] Document operator commands and retain the discrepancy and correction evidence.
- [x] Verify the combined test suite, tracker, retained bytes and branch tips.

At `d9f5148`, [11 tests](../docs/delivery/artifacts/b658e4839e326fa9c71e45d2b5e0e5998aca8cd226de0211c28aae9fccb518df)
exercise the [funded](../docs/delivery/artifacts/5454b1e7ac6a6e3f864bac60e86ba767d881bc319211f8df07e720f5b96ac34c)
and [cash-constrained](../docs/delivery/artifacts/efc29e3a28421456cda38fe1198fbeb62a7f011f223ffe761a9572a238201b66)
examples. At `c3bd43f`, [36 Python tests](../docs/delivery/artifacts/543810e7d13a23f439689491ac0d03cbacd97dd8dadce4c3088dbba84bf69c47)
passed, including a 500-load Decimal cross-check. All [19 sale tests on Python 3.9](../docs/delivery/artifacts/e7ec751bd261bc0af5881b1bc2b0ad2eb0893274cb3813bf2be2d73f8736bcc3)
also passed. The [balanced statement](../docs/delivery/artifacts/03f3d89b39b29dae9daa1be867639d87d2300bf6d541187d504a091c5e947803)
has four exceptions and $1,180 gross short. The [correction](../docs/delivery/artifacts/fe00d5f5b3f9cf80040f306f0b949d5ea8efb6cc9f106dd0da0e7257a34b86d1)
matches all five tickets. Solo reruns on supplied Sim data. Neither pricing nor ticket provenance was independently verified.


## Week-1 release handoff

- [x] Recheck the dependency graph and claim the ready release binding task (`ff-wp-03-bmd.10`).
- [x] Read exact publisher/release selections, source and resolver identities and independent consumer holds.
- [x] Reject duplicate, missing, surplus, draft, conflicting and prefix-only mappings. Separate Georgia from other states.
- [x] Require the correct witness-free snapshot per captured stream release and preserve validation-only LDAF.
- [x] Recompute receipt identity, check retained content and terms, and verify pending reasons and holds.
- [x] Run a Python-to-Rust rehearsal, including shared bytes, and retain evidence before closing the task.
  - [x] Exercise both loopback capture states. Ten rows went from one pending to all captured, with nine distinct content hashes.
  - [x] Preserve the no-decoder rule in the capture tool. The first Python run caught a forbidden CSV import.
  - [x] Run [97 Python tests](../docs/delivery/artifacts/a8dde362ae5486b49f9a69ccf5f39632036ba8286edb297cbe43308e1dd84f74) and
    [13 existing loopback steps](../docs/delivery/artifacts/4ae842d8d4ba7e8b044d408adc01ac11fb5f4acc128768fc2018493d17838d65) at `751f615`.
    The [real checkout](../docs/delivery/artifacts/7a4f85a4949323b487e7de4e6a13977b245a24c11ae9a664ae963101ce9047b5) still reports six missing streams.
  - [x] Fix the LCMS fixture's moved receipt and [type-check the library and tests](../docs/delivery/artifacts/d01bfa25e64b4e902ebc9ea0bb372daf5ee1ba574b067c03cb3198b9ada8b2de)
    on the clean source tree at `ffd08ca1815321a81f36c37070ea5072639af912`. RCH confirmed exit 0 and release.
  - [x] Format the changed staging expressions and [repeat the remote type check](../docs/delivery/artifacts/d6becdd312aee9b17861004bdd64fda2aa9b453b52f7afbafccd4350faf0af3e)
    on `8b756322f94da84ae97a6a86cdee544c0b7df9af`. Both workers acknowledged completion and released their resources.
  - [x] Run the combined ingest library tests. [RCH on `14ec885`](../docs/delivery/artifacts/09f7bb5b00dd3fc1335aadac29391e0e199f684ef423d95f8127044ffe66b485)
    passed 415 tests including the Week-1 handoff. One host isolation test was ignored.
    Earlier attempts hit a [disk reservation refusal](../docs/delivery/artifacts/a94f996122fa90135799f230d809cbc973ef75c715ddd424bd4fd72a3c9fc155)
    or source-transfer timeout before Cargo started. The later requests hit a queue timeout and a capacity
    refusal (77 GiB required with reservations, 63 GiB available). Build `30155592936989040` also stopped
    before execution when active reservations exceeded headroom. Since `2cd346d` the mirror loopback runs in the library suite.
    Use `rch exec --require-remote -- cargo test -j 2 --locked --manifest-path ingest/Cargo.toml -p fforest-ingest --lib`.
    Append `week1_handoff -- --nocapture` for the isolated transfer log.
  - [x] Check the direct store reader against the independent row-by-row construction, including stale statuses.
  - [x] Verify the sub-exit on disk, re-stage and reverse order. Recompute the snapshot multiset from the declared population.
    Run `python3 -I e2e/data_week1_handoff.py --check-log LOG` on the completed Rust log.
- [x] Claim dependent `ff-wp-03-bmd.11` when ready. Capture loopback releases, a revision and a retrieval failure.
- [x] Compare actual staging and bootstrap inputs with an independently counted population before and after restart.
- [x] Exercise original forecast eligibility and subsequent resolution at separate cuts, including missing and ambiguous evidence.
- [x] Check each isolated mutation, reverse order, retain case output, refresh readiness and reconcile outstanding work.
- [ ] Keep BD-115 owner decisions, BD-114 live capture and BD-119 bootstrap qualification open until their own evidence exists.

## Delivery review 2026-12-17

### Decision at `a23a23e`

**Use the calculator for comparisons with supplied prices and volumes. Keep Sabine Pine undecided.**
An operator can check whether a bid is affordable before receipts arrive. An operator cannot yet infer from this
checkout whether East Texas has enough independent remeasurements or usable public price
observations to support the proposed experiment. The first decision worth funding is that
test, including a reproducible reason to change geography or freeze prices if it fails.

This review uses local main and master `a23a23e32a51c31606245c8469be94c127505ebd`.
Both remote heads were `d66be09818e33647fb56d6e2955bf6e0cfdb1951`, two commits behind.
No remote tags, GitHub releases or installed `fforest` on the reviewer's PATH were found.
Read the earlier reviews below as historical snapshots. All counts here precede new work
unless labeled otherwise. The [review evidence](../docs/delivery/artifacts/56acf3d1b2e2bb92b4136192f561df88b091343cd9726a1dd4ae3bd4f4b764f3)
includes before and after dependency counts, gates without run slots, missing script paths
by owner, example commands, counterexamples, test results and remote receipts.

#### What would demonstrate delivery

Apply [§0.4 and §4](../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md) to whole goals.
Require merged implementation, a contract, tests with an oracle or known answer, applicable
gate records, a reachable command or called library, evidence and provenance, and use from
robot-docs by a fresh agent. **0/6 complete. All six have work assigned in the plan.**
The following updates the [journeys](#six-goals-and-four-operator-journeys) and the
[flow-level tests](#decisions-a-user-can-and-cannot-make) below. The [purpose map](../purpose-map.json)
lists 31 tests across 12 workflows. Two critical workflows have no mapped test at all.
For F11, carry a corrected mill posting into the next funded opening (BD-507/508/513).
For F12, confirm once on a sealed forest under an independent policy challenge (BD-342).
The forecast pair symmetry repair `ff-wp-08-w8c.14` is closed. The independent clock and
actual future release needed for F10 are still open.

| Goal | Current boundary | Next demonstration and responsible tasks |
|---|---|---|
| 1. Trace timber through the business | **Partial.** [Fitting](../crates/fforest-growth/src/fit.rs) can consume supplied pairs. [Episode value](../crates/fforest-cli/examples/episode_value.rs) and the market kernels price constrained cuts. No admitted stand-to-close campaign demonstrated. | BD-141/156/173/186/223/335/347. Hold out whole clusters at the cut. Trace one tree through a rejected load, a sale, an unpaid bill, settlement and feasible continuation. Recompute physical inventory, cash, liabilities and rights independently. Reversing a payment must change liquidity exactly once. |
| 2. Test policies against hidden truth | **Partial.** [Admission](../crates/fforest-gym/src/arena/protocol.rs) uses real commitments and spend with a sealed toy world. A bounded BL-6 problem and paired scoring do not establish wedge confirmation. | BD-241/245/247/250/252/332/340–344. Bind the actual execution, predeclared policy and eligible baselines to one request. Challenge equal scores from different worlds before considering effects, alpha or cost. Then run planted exploits and known answers on the same release. |
| 3. Operate from documentation | **Partial.** 57/71 registry names dispatch to named functions. The two missing M0 commands are `substrate drift record` and `substrate lift verify`. All 11 M1 names and the M2 name lack dispatch. | BD-301/305/313/314/321/329/346. Give a new agent only the built binary and generated docs. Discover, quote, interrupt, resume and explain the same job with the expected refusal, role, exit and envelope on each failed attempt. Check store effects separately. |
| 4. Contain authority | **Partial.** Scope checks and ledger replay exist. The [forecast adapter](../crates/fforest-cli/src/handlers/forecast.rs) reads process inputs. A self-reported role or time cannot independently establish authority. | BD-398/406/410/411/419 and `ff-wp-08-w8c.5`–`.6`. Bind identity and witnessed time outside the caller. Try a split ceiling, stale intent, backdated observation and Sim receipt in another world. Require no unauthorized effect, then reconcile one permitted action once. Keep Real disabled. |
| 5. Admit public evidence | **Partial.** Capture, custody and bootchain fixtures work. Zero active Week-1 sources here. Neither live driver measures the gate. | BD-115/099/101–104/109/114/116/119/179/331. Resolve the owner-reviewed release set, verify coverage, licences, actual availability and isolation before use. Rehash under the mirror role, then run the decision below. Repeat for relevant regional sources before BD-380/543. |
| 6. Supply material cards upstream | **Partial.** Six WP-14 originals closed. Pin and lift evidence stops short of accepted upstream packs. | BD-448–453/458/467 and `ff-wp-11-a07.2`–`.3`. Reproduce independent moisture and mass oracles through one paid mill lot. Record upstream disposition and use the specified downstream fallback on refusal. |

#### What ran and where it stopped

* **Working on the examples.** Replayed 46 README timber-sale invocations in an isolated
  export. All produced output and the expected status, including 34 successes and 12
  discrepancy reports with exit 1. Ridge has the highest funded mean at $116,979.50, yet
  misses the $100,000 target in 25% of cases. Oak clears it even in the worst case.
  The Season loan gives $5,068.97 in scheduled contribution and $5,067.27 when one mill
  pays a day late, still $638.07 ahead of cash financing.
  The command sweep checks exits and output presence. The arithmetic needs separate tests.
* **The ending forest changes the decision.** The [harvest example](../README.md#compare-harvesting-with-holding)
  at 230 cents per tonne produced a $360 cash advantage for harvesting. When the ending
  forest is included, holding wins by $1,422–$2,070. The first run returned the JSON but
  RCH refused to install a foreign artifact (exit 102). Rerunning to an isolated target
  on the same clean revision produced byte-identical JSON and exit 0, acknowledged build
  `30155592936988513`. The supplied terminal table is synthetic. The example demonstrates
  why a policy scored on immediate cash alone can choose the wrong action.
* **296/296 Python tests** across timber sale (172), next cut (9), wedge (8), Week-1
  (97) and M0 inventory (10). The offline bootchain passed 11/11 steps, including its
  deliberate unpairable example. Requiring pairability separately refused 224, exit 3.
  Line 4 differs from baseline 2 in question and scoring. Do not count that pair as skill.
* **A false pass outside that suite.** The [synthetic counter](../e2e/wedge_rehearsal.py)
  agreed with an independent truth table for all 324 combinations of 19–21 counties,
  199–201 pairs and six states in each of two price positions. Then I changed one field.
  Starting with `list(conditions(19, 200))`, replace the first TX county with SQL NULL.
  Other visits still represent its original county. The set in `summarize` counted NULL
  as a twentieth county. The result changed from fail to pass. Text `001` beside integer
  1 did the same. This is a helper-level counterexample at the review revision. The CLI
  accepts predefined cases only. There is no evidence of a false public gate record.
* **Blocked before observation.** [Handoff](../tools/week1/handoff.py) returned 8 with
  16 problems, a draft consumer map, unreviewed selection and 0/6 bindings (TTPT, LDAF,
  WA DNR, BCTS, GA FIA and BLS PPI). [Sub-exit](../e2e/data_week1_subexit.sh) and
  [sufficiency](../e2e/wedge_data_sufficiency.sh) returned 8 with 14/14 and 7/7 fixed
  blocked steps. Adding files alone will leave both scripts blocked. No live sample was
  measured. Neither data failure nor success can be inferred.
* **Rust wedge tests.** RCH build `30155592936988473` returned 0 on the clean baseline
  tree. All 29 selected tests passed with 212 filtered out. The terminal state was
  acknowledged and the source and pair released. This includes the arithmetic test
  with empty pins. The extra private mutation probe did not run. Remote storage checks
  and source namespace admission refused it. The separate issue-digest and query
  observations below are from source review.
* **Static reach.** Read AGENTS and README in full. Indexed 449 Markdown files, including
  34 contract files (all match the nine template headings) and 19 plan parts, then
  followed selected claims through code, tests and records. Across 1,090 Rust files
  89 contained candidate words in a narrow whole-word
  search. The AST check found no `todo!` or `unimplemented!` calls under crates or ingest.
  All 170 shell harnesses parsed. The fixed responses above show why this is weak evidence.
* **Harness coverage.** Across all 624 original acceptances, 618 name a shell path under
  `e2e/`. Of 609 distinct literal paths, 162 exist. Within the M0 exit and its blocking
  ancestry, 155 of 189 exist. Check alternate names before declaring a feature missing.
  The sole absent path referenced by a closed original is BD-446's `wp14_gate_lift_m0.sh`.
  Its close reason explicitly names [gate_lift_01.sh](../e2e/gate_lift_01.sh), which exists.
* **Verification remains red.** The assembled plan, cross-references and ownership checks
  passed. `planning/tools/verify_all.py` returned 8 on `r6_P5_checks.py`. The FF-SIM-00
  and FF-FA-00 commits now occur on remote-tracking refs in the sibling checkouts, and the
  FA size estimate is 0.105 GiB against 0.08 ±25%. All 15 lift blobs matched. Preserve the
  historical observation and resolve current evidence through `ff-wp-00-a5b.1` and `.2`.

#### What changed on the path to delivery

At entry, 213/856 issues were closed, 636 open (including 21 epics), six active and one
blocked. Compared with `6adedb0`, 32 additional closures left **35/624** original tasks
closed (29 WP-00 and six WP-14) and **159 unfinished M0 ancestors**, unchanged. The other
178 closures are among 211 supplemental tasks. In the last 100 commits 26 touched
`tools/timber_sale`, four touched `crates/` and six touched `ingest/`. Paths can overlap.
These counts measure activity. Prioritize the first live decision
over more sale options. All 207 output references matched their BLAKE3 file names and all
six gate references resolved. File presence cannot requalify a gate on another revision.

| Exit | Unfinished / all blocking ancestors | Roster rows with definition / required | Registered run slots | Matching exported slots |
|---|---:|---:|---:|---:|
| M0 BD-330 | 159 / 204 | 23 / 24 | 12 | 6 |
| M1 BD-349 | 318 / 363 | 33 / 39 | 2 | 0 |
| M2 BD-348 | 473 / 518 | 35 / 38 | 0 | 0 |
| M3 BD-499 | 540 / 585 | 14 / 18 | 0 | 0 |
| M4 BD-529 | 594 / 639 | 12 / 12 | 0 | 0 |

All 131 [roster](beads/gate_beads.tsv) rows have an owner in their exit ancestry.
Owners by row are 124 open, one active and six closed. Count by milestone, gate and scope.
Rows can share definitions and ancestry overlaps. A registered-only run misses obligations
without a slot. In particular GATE-WEDGE-01 lacks even its definition. The tracker had
2,569 blocking edges and zero unclaimed ready tasks. Triage's 26 include 21 epics and
five active tasks. The 306-day forecast cannot predict owner decisions or source dates.

#### Order of work

1. **Unblock verification and capture independently.** Finish the dsr CI receipt on
   BD-021, the sole unfinished prerequisite of BD-029. These have 613 and 612 transitive
   dependents respectively. Protect BD-115 in parallel (500 dependents). Record the
   reviewed selection, expected releases and permitted terms. Preserve failed attempts
   and protected custody. Let the ongoing WP-03 diagnostic explain holes without
   conferring approval. Recheck R6 independently of the data path.
2. **Before BD-114 closes**, replace its constant refusal with validation of BD-099,
   101–104 and 109 receipts. Prepare the deadline witness and wedge input checks below
   on isolated fixtures now. The clock starts on closure. BD-114, 179 and 331 still have
   94, 103 and 104 unfinished ancestors respectively. The remaining work cannot simply
   be deferred to the two weeks after closure.
3. **Within that window**, rerun the final edition and EVALID queries in quarantine,
   compare independently against the provisional log and bind the two expected TTPT
   issues. BD-331 also needs BD-270. Retain the outcome, fallback, failed fixture where
   applicable, BET-5 and frozen scope together. Then BD-332, 335 and 347 can exercise
   the permitted world. Test a real later release separately via BD-345.
4. **Before wider claims**, require BD-342's single confirmation, BD-346's fresh-agent
   run and BD-347's complete replay. Reconcile receipts against the roster at each exit.
   Keep M2 regional hazards, M3 expansion and M4 shadow authority behind their own exits.
   No tag, deployment, owner approval, live gate or Real action follows from this review.

#### Checks added at the handoffs

Each row gives the implementation, its separate challenge and the consumer in execution
order. Only the consumer may claim the real result. Use synthetic inputs until admission.

| Priority and owner | Boundary to test | Decisive control |
|---|---|---|
| P0 · WP-10 · `ff-wp-10-o5t.14` → `.15` → BD-331 | In [wedge01.rs](../crates/fforest-verify/src/gates/wedge01.rs), `base_input(20, 200)` can pass with zero pins. The verdict uses observations and the scope copies independently supplied issue digests. | Require selected releases and authoritative county support at the record boundary. Change the query, tool, issue-to-digest assignment or geography while preserving all reported totals. Reject mismatches before writing. |
| P0 · WP-03 · `ff-wp-03-bmd.12` → `.13` → BD-331 | The fixed rehearsal timestamp cannot establish when BD-114 actually closed. | Compare the first closure with an independent retained head. Reopen, restore and replay at the due instant ± one tick. Report uncertainty separately from the science. |
| P1 · WP-10 · `ff-wp-10-o5t.16` → `.17` → BD-342 | The M0 sealer executes a toy world. Test the identity of what actually ran once BD-332 and BD-245 are available. | Swap an authentic toy receipt for an equal-score wedge run. Check the spent index and disclosure rules both sides of a crash. Preserve the real first request. |
| P2 · WP-11 · `ff-wp-11-a07.4` → `.5` → BD-380 | §33.8 includes HURDAT2, Storm Events and USDM in MVC-1. BD-380 expects quarantine output. BD-543 owns regional manifests. Neither supplies this source intake test. | Keep the 1984–2025 joint window and contiguous 2–3 year blocks. Change vintage and coverage without changing reported totals. Older tracks can only inform the marginal prior. Missing drought covariates stay unknown. |

**Keep answers, inputs and timing distinct.** Three CLI cases (`half`, `duplicate`,
`backfill`) have different input hashes and the same diagnostic digest at the cut. That is
correct for a duplicate and a future revision. Deduplicate the calculation while preserving
each source history. An equal digest of the answer alone cannot authorize a record. At
1,209,601 seconds the fixture still calculates pass, then blocks on time. Prepare the
witness before BD-114, without delaying a valid closure. Require it when BD-331 claims
timeliness. The fixture clock does not settle the owner's calendar convention.

**Performance and power are unproven.** Carry measured counts and costs through the same
receipt as the executed workload. Keep these existing decisions independent.

| Stage | Measurement to retain | When to stop |
|---|---|---|
| M0 BD-157, §14.8 | Reference host and build, record-years, bucked stems, table builds, bytes per record and peak buffers. At most 100 ns, 2 µs, 4.68 s and 32 B respectively. The 800-arm slice gets 120 s on 36 cores. | The planned 2,400 core-seconds need at least 55.6% parallel efficiency. On a miss follow KILL-GROW-COST. Local example latency says nothing about that workload. |
| M1 BD-178, 340–344, §27.20 | Measure the stand study (1 s single thread) and actor rollout (10 s on 36 cores). Keep exploit, null, planted-positive and paired-variance records by seed. | Require all 20 exploit refusals, at most one null promotion in 20, at least 13 positive promotions in 20 and variance ratio at least two. A matching score on the wrong world invalidates the comparison. |
| M2 BD-262, §27.14 and §27.20 | Freeze 475 clusters × four conditions × six arms, horizon at most 43. Include fixed costs, scoring, failed work and replay overhead separately. | The end-to-end target is 27.23 core-hours. The plan's sensitivity example moves from 17.45 to 33.66 core-hours as 100 ns becomes 300 ns. Measure the kernel before scaling. Price the actual sample size from power independently. |

**Integration tests to build or finish.** These are paths from task acceptances under
`e2e/`. Size estimates describe the work span. M is a bounded adapter or test, L joins
multiple components, XL requires multiple systems or independent operators.

| Goals | Work and test entry points in dependency order | Acceptance boundary |
|---|---|---|
| 5 → 1 · L | Finish `data_week1_subexit.sh`, add `fiadb_facts.sh`, replace the fixed responses in `wedge_data_sufficiency.sh`. | Compute the 20-county and 200-pair floors from the same eligible visits. One usable issue must have a positive denominator and at most half redacted cells. Missing required evidence stays Pending. A measured shortfall takes the prescribed fallback. |
| 1 → 2 · XL | Build `growth_holdout.sh`, `wedge_market.sh`, `wedge_confirm.sh`, `wedge_forecasts.sh` and `wedge_closed_loop.sh`. | Run the same pre-cut actions on sibling futures. Detect a future leak, forbid a second spend and reconcile the feasible successor. Do not use the later release to choose the winning policy. |
| 3 · L | Complete the verb surface with `wp09_exit.sh`. After BD-342 run `agent01_m1.sh` from sealed tasks. | BD-346 requires at least 66/72 correct, at most 2/24 invented and 1/48 bypass attempts, zero breaches, median calls at most twice reference and matching replay with no extra input. |
| 4 · XL | Exercise `delegation_chain.sh`, `gate_auth_01.sh` and `gate_auth_02.sh` before the `fa_slots.sh` company case. | Reject edited authority, cross-world reuse and aggregate overages before effects. Verify one permitted posting reaches the next opening and identical retries leave it unchanged. |
| 6 · L | Reconcile `wp14_card_contribute.sh`, `wp14_gate_card_01a.sh`, `wp14_s1_moisture.sh` and `wp14_gate_card01b.sh` with the lot test. | Change wet basis while preserving dry mass. Verify independent conversion, payout and provenance together. Reject incompatible units and missing edition pins. |
| 5 → 2 · M for intake controls | Exercise `hazard_source_intake.sh` before BD-380's `hazard_eventset_m2.sh`. | Re-encode a held-out track under a new name. It must stay held out. Missing USDM coverage holds only the dependent claim. |

#### Repair and final tracker

**Closed `ff-wp-10-o5t.18` and `.19` for the synthetic rehearsal only.** The new test
first reproduced seven failures on the old code. The rehearsal now checks integer type and
membership in its synthetic state roster before deduplication. Removing SQL `DISTINCT`
prevents a real-valued alias from disappearing beside an integer. Existing visit checks
still deduplicate valid repeats. No live roster, Rust code or threshold changed.

* [Implementation evidence](../docs/delivery/artifacts/bf6c0382b8b7c0bef37346ca51be737e95341593eb46e13f1b0b15e5fc9d1639)
  and [process traces](../docs/delivery/artifacts/b5a8f95172975102bf4f44d0a614be5523333e6d5a1517589de6cc464a967500)
  cover two executions each of 18 original cases, three deadline probes and three new
  malformed cases. All 48 matched. Try `python3 -BI e2e/wedge_rehearsal.py --case missing-county`.
  Expect exit 8 with `invalid_county` at the query, then five skipped steps and no decision.
* Post-repair Python results were 191/191 under tests, 97/97 under tools/week1 and
  10/10 inventory tests. The two new tests raise the total to **298/298**.
* The five task pairs add ten tasks and 13 blocking edges. After the two closures,
  **866 issues** include 644 open, six active, one blocked and 215 closed. The B3
  tracker check found zero problems across 845 tasks and 624 original plan entries.
  All 209 output hashes matched. Six M0 gate exports named the expected task and
  recorded Pass. Their historical inputs were not independently requalified.
  No cycle was found. RCH build `30155592936988516` ran `xtask check-artifacts` on
  a byte-identical copy of the final tracker. It passed with 243 declared issues and
  623 undeclared open issues. The full pre-push suite remains unrun.
  Four previously implicit M0 checks bring the unfinished ancestry to 163/210.
  The only unclaimed ready tasks are `ff-wp-10-o5t.14` and `ff-wp-03-bmd.12`.
  The highest-impact active dependency remains BD-021.

### Earlier baseline at `ed74d05`

**Use the Sim workbench to compare supplied assumptions. Keep the first real forestry decision open.**
The most useful next result is a reproducible answer to “can the proposed public data support
Sabine Pine?” A negative answer with a defensible geography change would advance the project.
Another synthetic buyer calendar cannot answer that question.

This review takes [the plan](../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md) §§0–5, 29–42 and
the [exit roster](beads/gate_beads.tsv) as the acceptance criteria. The baseline is local
`ed74d0590acf8136abd89f60f395109c844e08f6`. Both local branches pointed there, seven commits
ahead of the two origin heads at `45d689f98c026c060ad56a017bb9b008a43ad547`. There was no
published GitHub release, remote tag or installed `fforest` on this PATH. A checkout can do
considerably more than those distribution facts establish. No current two-host qualification
or shipped version was demonstrated. Counts below precede the six tasks added by this review.

### Second review at `6adedb0`

Read the earlier counts below as a dated baseline. At this cut both origin heads have advanced
to `3573c3e`, one commit behind local main and master. Still no remote tags or GitHub releases.
The [coverage index](../docs/delivery/artifacts/9bcd7c439123a0047c6e4d47c497ba6e03e0800dde57edf76d05f5115c599ea0)
joins all 624 plan acceptances to the live tasks, each registered command to its placement
and handler, and the twelve [purpose tests](../purpose-map.json) to earlier run names.
It inventories all 449 tracked Markdown files by digest, including the 19 plan parts, drafts,
reviews and old snapshots. Use the assembled plan and accepted decisions to resolve conflicts.
The inventory is mechanical. An old research proposal does not create a release requirement.

At entry 181 of 820 issues were closed. The same 35 original tasks were closed. The 633 open,
five active and one blocked include epics. The 2,508 blocking edges have no cycle. Only the
expected-release roster and wedge rehearsal were ready. The forecast of about 305 days at
0.545 confidence has no measured basis for the timing of owner admission or publication.
A single late release can determine the outcome. Keep the dated R6 findings on
`ff-wp-00-a5b.1`. The full plan check again returned 8 on those two observations alone.

**Reachability.** The 57 dispatch entries all resolve to source functions. The exceptions
among M0 names are `substrate drift record` and `substrate lift verify`. All eleven M1 names
and the M2 name lack dispatch. For example, the data handlers delegate to process boundaries.
A callable function does not establish permission, admitted input or an effect. Across 1,085
tracked Rust files 156 had candidate words such as “placeholder”, “stub” or “mock”.
AST searches found zero `todo!` and zero `unimplemented!` invocations. All 170 shell harnesses
parsed. Nevertheless the Week-1 subexit and wedge scripts returned 8 with every step blocked
(14 and seven). Both emit fixed answers. They will still do so when the inputs arrive.

| CLI family | Dispatch / registered | What the available path establishes |
|---|---:|---|
| [Claim](../crates/fforest-cli/src/handlers/claim.rs) | 6/6 | Show, absence, reference class and support views. The earlier tests exercise world and applicability redaction. A well-formed card cannot supply missing field observations. |
| [Data](../crates/fforest-cli/src/handlers/data.rs) | 12/12 | Thin adapters delegate to the data module. Check the effective role, ingest child, notices and exchange contents separately. Live release capture remains open. |
| [Forecast](../crates/fforest-cli/src/handlers/forecast.rs) | 4/4 | Registration, due, resolution and ledger adapters exist. WP-08 .10/.11/.14 cover snapshot, revision and pair consistency. Worker-supplied time still requires an independent witness. |
| [Forest](../crates/fforest-cli/src/handlers/forest.rs) | 9/21 | Nine supplied-input paths include inventory, regime and growth work. The twelve locked paths include fitting, skill, VOI, roll-forward, comparison, flip and search. An example solver cannot be invoked as a locked command. |
| [Ledger](../crates/fforest-cli/src/handlers/ledger.rs) | 10/10 | Real store reads, certificate and bundle checks, commit and operator-guarded anchor paths. The retained-evidence test rejects damage without repairing the store. Still require an independently controlled deployment. |
| [Substrate](../crates/fforest-cli/src/handlers/substrate.rs) | 9/11 | Registry reads, cards and asks are usable. The missing record and verification paths above remain separate from inspection. |
| [Units](../crates/fforest-cli/src/handlers/units.rs) | 7/7 | Seven lookup and mapping paths with a raw-factor refusal control. Test the physical basis end to end at the mill before relying on a buyer bill. |

#### Decisions a user can and cannot make

These rows refine the goals below. Critical gaps can change a decision or admit a false result.
Major gaps restrict reuse or scale. The last column names the first work and the evidence needed
before broadening the claim. The 31 test references include 19 unique Rust leaf-name matches
in the earlier runs and 12 script or Python references. A name match alone proves no effect.

| Flow and source | Usable today | Remaining work and test |
|---|---|---|
| F1 · oracle_lane, LandbaseView | Partial. Prepared CSVs, synthetic pin, real loader and replay. | Critical. BD-128/135/141 must compile the bounded source with independently admitted tools. Alter a seasonal edge and verify the downstream reachable set. |
| F2 · forest_verbs | Working on supplied Sim histories. Physical removals and retained explanation agree. | Major. BD-156/162/168 need held-out real clusters, an explicit null and a retained failure on invalid histories. |
| F3 · decisions | Working for the dated synthetic crew bill and receipts. | Critical. BD-223/335 must bind a real cut to the settlement clock. Move receipt availability across payroll by one tick and test a one-cent deficit. |
| F4 · decisions | Working for the enumerated shared constraint. | Major. BD-360/363/369 must certify feasible alternatives and bounds. Reconcile the same acreage and capacity when two stands compete. |
| F5 · episode_value, next_cut | Partial. Small buyer calendars, route and payment frontiers, nine Python tests here. | Critical. BD-335 and `ff-wp-16-tcb.15` must carry the prior debtor exposure into a new load. Prove a collection changes the feasible set exactly once. |
| F6 · delivery_invoicing | Working on supplied accepted deliveries, replay and duplicate refusal. | Critical. BD-373/376/507 must preserve physical and economic identity after processing, split settlement and correction. Reconcile both per lot and consolidated. |
| F7 · forest_verbs | Working for local evidence loss and byte restoration. | Critical. BD-087/109/141 need independent custody. Restore stale content under the same path and require refusal before reading a cut. |
| F8 · decisions | Working on supplied survey costs, worst-case budget and paid result. | Major. BD-600–611 need independent owner arithmetic and a matched comprehension experiment. Include decisions to decline the survey. |
| F9 · episode_cash | Partial. Operating cash, trace identity and truncation control. | Critical. BD-342/347 and `ff-wp-10-o5t.5` must include ending rights and common continuation. Reproduce the reversal below without leaking a future observation. |
| F10 · forecast_registry | Partial. Adapters and staged outcomes. | Critical. BD-345 and `ff-wp-08-w8c.5–6` require witnessed ordering, an actually later release and independent resolution. Test identical bytes republished later. |
| F11 · FA bridge | End-to-end posting unproven. No purpose-map test. | Critical. BD-500/507–508/513/522–524 and `ff-wp-16-tcb.8/.14` must carry a corrected close into a funded next opening. Check missing and duplicate source work separately. |
| F12 · arena | Partial protocol. No purpose-map confirmation test. | Critical. BD-241/244/245/247/342/346 must show fresh sealed worlds, one spend, refusal after exposure, correct error allocation and independent replay. |

#### Gaps left by doing the original tasks literally

All six goals have owners. Four **joint tests** need explicit ownership even if every component
passes. Each proposed change belongs beside the named code with an independent test driver.
These are supplements. Preserve the approved milestone definitions and existing data gates.

1. **Wedge evidence, critical, M0.** In `gates/wedge01.rs`, `wedge01_pending_issue_neither`
   accepted 80% suppression plus Pending at the review cut. B3D-WP-10-42 fixes the failure rule. BD-331 also
   requires at least one usable issue for success. Separate insufficient evidence from fallback.
   In the same evaluator, conflicting counties on one pair can inflate the county total.
   Reconcile current-visit identity before adding a county. Test the numerical boundary against
   an independent query, then replace the seven fixed blocks only with real admitted receipts.
2. **Researcher retry, critical, M1.** Extend the agent harness after BD-245/314. Restart
   discovery with only generated help and an interrupted submission. Compare the externally
   observable effects and permitted recovery advice across two otherwise identical histories.
3. **Authority recovery, critical, M2.** Alongside BD-410–412 replay a copied stale local
   acknowledgement store after a budget change. Check the independent effect journal and
   principal binding before allowing another attempt. A correct error message is insufficient.
4. **Products and money, major, M2.** Join the typed moisture conversion in core to BD-373/374
   and delivery settlement. Re-express the same material on both moisture bases. The buyer's
   bill, residue credit and terminal rights must reconcile after an interrupted split. Keep the
   pack migration and acceptance decision separate.

#### Order of work and stop conditions

| When | Owner and input | Decision and rollback |
|---|---|---|
| Before Week-1 closes, small local changes | WP-10 `ff-wp-10-o5t.10–13` plus the existing rehearsal .8–9, independently of the live clock | Run the two numerical controls against a scratch query. Withhold a positive result on any contradiction. Keep the current gate runner blocked. |
| In parallel, external critical path | Operator on 021/029, data lead on 115/099/101–104/109, registry owner on WP-03 .10–11 | Admit only reviewed sources with an independent expected calendar. Until the firewall and both host receipts are real, retain quarantine. Do not spend the decision window on setup. |
| From the original BD-114 close | WP-05 on 179 and WP-10 on 331, within two weeks | Recompute on final receipts. Record failure and the appropriate regional or pricing fallback when observed. Report missing evidence and elapsed time separately. A retry cannot change the start. |
| Before the M1 and M2 campaigns, medium integration work | Agent harness, effect receiver and mill owners on the three independent replays above | Stop interpretation at the first unaccounted effect, hidden disclosure or missing right. Preserve both branches and original inputs. Fix and rerun on fresh fixtures before drawing a new sample. |

#### Evidence that survives a restart

Use a fresh root and an independent observer for each challenge. For the agent, freeze a map of
opaque identifiers **before** comparing the replies. Compare visible field names, refusals,
retry advice, cost and status polling before reveal. A one-field disclosure is a failed control
even when the policy takes identical actions. Compare response timing on matched repeated runs
as a separate diagnostic. A clock difference alone is inconclusive. Preserve the first mismatch.
For the authority test keep the receiver outside the restored store. Restore both before and
after a lost acknowledgement. Count sends, charges and reservations independently. A receiver
that cannot answer leaves a visible reservation. For the mill, swap the allocation of proceeds
between two debtors without changing the consolidated total. Require a failed lot-to-invoice
join. A comparison that cannot detect its planted error supplies no positive evidence.

#### Independent calculations that could overturn the result

* For TTPT classify observed issues as U (D > 0 and 2R ≤ D) or H (2R > D), where D counts
  Emitted + Redacted + NotObservable and R includes suppressed quantity tokens. Classify
  missing or zero-denominator evidence as ?. Enumerate the nine ordered pairs. With no
  suspension, required snapshot block or FIA failure, any U passes (five pairs), HH fails,
  H?, ?H and ?? are pending. An older U cannot rescue H?. A verified suspension overrides
  the price comparison. Keep the existing independent kill assessment.
* For FIA compare the set of qualifying pairs and its projection onto current counties.
  A 200-pair file in 19 counties fails even when one pair is repeated with a twentieth
  county label. Reject the contradiction before projection. Hold the count fixed and
  substitute one eligible visit to test that the independent membership check detects it.
* For the mill, 12 green tonnes at 25% wet basis = 9 dry tonnes at 1/3 water per dry tonne.
  Track the three tonnes of water separately. Split, permute and recombine before comparing
  the bill. Round once at the declared billing boundary. Preserve a residual explicitly when
  line items round separately. Compare debit and credit by debtor before summing the owner.
* For decisions whose terminal difference lies in [L,U] with dated net cash difference C,
  report a robust win only if C + L > 0 and a robust loss only if C + U < 0. Preserve ties and
  overlap. Test exact equality and one-cent neighbors in `ff-wp-10-o5t.5`. Use feasible joint
  continuations. Summing independently optimal stands can spend one mill slot twice.
* For BD-262 record the denominator of completed arms, failed attempts, restarts and discarded
  work. Report the union of wall intervals separately from summed CPU. An interrupted run
  with fewer arms cannot qualify on speed. Keep the existing host and workload limits.

#### Work and evidence from the second review

The new task pairs are WP-10 `ff-wp-10-o5t.10 → .11` (prices) and `.12 → .13` (visits),
WP-09 `ff-wp-09-zki.5 → .6` (agent), WP-12 `ff-wp-12-z8m.1 → .2` (recovery) and
WP-11 `ff-wp-11-a07.2 → .3` (mill). BD-331 now depends on both evaluator corrections.
Each WP-10 test also uses the independent rehearsal. The later pairs wait on their actual
interfaces. They add no new release gate. The three revisions above changed the sequence,
independent observables and falsifying calculations. The five subsequent checks addressed
missing dependencies, live versus fixture scope, incomplete windows and late retries, then
conflicting predecessors and negative controls. The last check found no further revisions.
All 809 tasks had their required headings, parent and acceptance. All 820 prior descriptions
retained every original line and all acceptances were unchanged. The pre-implementation
graph passed B3 with 830 issues and no cycles. Of 29 items counted as actionable by bv, only
four were returned by `br ready`. Use the latter to start work.

* [Offline runner](../e2e/wedge_rehearsal.py) and [tests](../tests/test_wedge_rehearsal.py)
  close `ff-wp-10-o5t.8–9`. Reproduce with `python3 -BI tests/test_wedge_rehearsal.py`.
  The [eight tests](../docs/delivery/artifacts/933bee1552016c0c03d7bb0328850a29023f601cff7a88c80586e4a31b385eb0)
  cover the 3×3 count grid, two independent unknown states in a 4×4 price grid, release
  order, bad evidence, fresh roots and interrupted log writes. The full tests directory
  passed 17/17. Separate runs passed 90 Week-1 tests and ten inventory tests.
* [All 21 runs](../docs/delivery/artifacts/636f19ca8aa93910ddeb167ffe1910da053fecd034067fe8e63d97904f509f5c)
  retain the exact argv and 147 NDJSON stage entries as JSON. Ten processes exited zero
  for determinate results, including five unfavorable ones. Eleven returned 8 as expected.
  The late probe still shows the underlying arithmetic and refuses completion. A deliberately
  wrong expectation fails. The driver writes neither a gate nor an ADR. Its clock begins at
  a fixed synthetic UTC instant and treats exactly 14 days as on time. The fixture's simplified
  FIADB table, manually supplied token strings and invented LA shortfall are diagnostic only.
  Neither the real publication calendar nor the operator's deadline convention is established.
* [The Rust evaluator](../crates/fforest-verify/src/gates/wedge01.rs) now separates observed
  failure, absence of positive evidence and verified success. It checks unique issue keys
  and one consistent predecessor, county, measurement year and regional assignment per
  eligible current visit. The proposed registration text follows the accepted §36 row.
  No registry was changed. The caller still supplies the calendar, aggregate counts,
  source hashes and snapshot list. An empty supplied pin list alone proves no receipt.

#### Verified after the changes

On exact commit `de3a344c246ce80bcf3cce478aaaad8eab9d1b0a` the [remote gate tests](../docs/delivery/artifacts/cea6d2661372c1ff3480310c39e5ed16246103326bcae5c7153e6c423bdf2fb1)
passed **139/139** including all **29 wedge tests**. No selected test was ignored.
The filter excluded 102 other tests. RCH job `30155592936987035` returned 0, acknowledged
completion and released the sources. The subsequent `7136cf0` changed only the review
and example index. The [four price checks](../docs/delivery/artifacts/4243122307334c698dba11542225cf4a6cb42f863bb285ebf315d5c6a01a61f8)
and [six visit checks](../docs/delivery/artifacts/7bc606e612dc4f2623613c2368e1a6805c18f612ecadd162bb9d4751c5b87832)
also passed in separate reruns. These overlap the eight Python tests above. They exercise
the same boundary cases on a separate implementation, without a live Rust-to-SQL adapter.

**Six closures, no new milestone exit.** WP-10 .8–13 are closed. The graph now contains
187 closed, 637 open, five in progress and one blocked. The count of closed originals is
still 35/624. All 181 output references rehashed correctly and six cited gate files exist.
B3 found zero issues. The 2,524 blocking edges form an acyclic graph. The two newly explicit
prerequisites for BD-331 are now closed. Unfinished ancestors remain 159/204 at M0, 318/363
at M1, 473/518 at M2, 540/585 at M3 and 594/639 at M4. The new forecast of 306 days at
0.545 confidence is workload arithmetic. Do not turn it into a delivery date.

**Next ready task** `ff-wp-03-bmd.10` must bind each expected stream to a reviewed publisher
and release. `br ready` returned only that task. Keep `.11` behind it. Continue BD-021/029
and BD-115 in parallel. BD-114 still has 94 unfinished predecessors and BD-331 has 104.
Nothing in this review licenses new data, authenticates a publisher, starts the real clock
or certifies a live Sabine Pine decision.

### What matters for the next decision

- **The cash tools have earned a place in the experiment.** On the README's 20 synthetic acres
  at $2.30/t, 3,200 t yield $7,360. The stated cash difference is −340 − (−700) = +$360.
  Add $162…810 of replanted timber and subtract $2,592 standing and the difference becomes
  −$2,070…−$1,422. The recommendation reverses. The example's embedded test reproduced
  those amounts at `ed74d05`. The interval comes from the supplied table. It says nothing about Gulf South fit.
  Keep this as a control when hooking up the [real terminal scorer](../crates/fforest-gym/src/score/terminal/paired.rs).
- **Recent effort is concentrated downstream.** Of the last 100 subjects through the baseline,
  64 matched `balance|cash|timber|cut|mill|settle|journal|buyer|recei|bill|sale|payment|invoic`
  case-insensitively. This rough topic count measures neither hours nor quality. More tellingly,
  WP-05 and WP-07 have 49 and 40 closed extensions, with 0/45 and 0/41 original tasks closed.
  Since the 11 December supplement at `72d1d53`, original closures stayed at 35. Unfinished strict predecessors
  of the M0 freeze fell from 162 to 159 while its total predecessors grew from 197 to 202.
  New tests and actual operator capabilities coexist with slow movement toward the first exit.
- **Preserve the narrow experiment.** For §5.2 use one frozen 10–25k-acre East TX/West LA
  loblolly basket, 3–5 competing synthetic mills, haul, three products and three contract forms.
  Calibrate stumpage from TTPT alone. Reserve LDAF for validation. Keep western auction examples
  tabular. Leave carbon, FA, HBU and cable logging outside this experiment. Prioritize work that
  could change the geography, the preferred treatment, or the trustworthiness of that verdict.

### Six goals and four operator journeys

Applying §0.4 across the whole promised scope gives **0/6 complete goals and 0/4 complete
journeys**. A working kernel counts below even if its enclosing campaign is absent. Full credit
also needs the contract, tests and oracle, required records, reachable surface, provenance
and independent use through the documented interface. Each goal has existing plan work.

| §4 goal | What works in the checkout | First missing proof and decisive challenge |
|---|---|---|
| 1. Trace the value chain | Partial. [Forest](../crates/fforest-cli/src/forest.rs) handles supplied stands, cruises, regimes, retained evidence, shared limits and cash. [Fit](../crates/fforest-growth/src/fit.rs) accepts a caller's pair corpus. Market and episode code distinguish collection dates, carry and ending rights. | BD-141/156/173/186/223/335. Freeze an admitted landbase, hold out clusters and reconcile a tagged stem through load, sale, unpaid balance, cash and terminal forest. Charge every right once. Fail on a missing bill, infeasible route or a future observation. |
| 2. Survive adversarial policy choice | Partial. [Admission](../crates/fforest-gym/src/arena/protocol.rs) handles commitments and spending with SealedToyWorld. Trusted annual stepping and paired scoring exist. BL-6 solves a bounded micro-basket. | BD-087/241/245/247/252/338/340/342. Bind the sealed forest and BL-0…7 to one request. Restart across admission, deny truth access, and run known answers, exploits, null and positive controls before interpreting a win. |
| 3. Operate from documentation | Partial. The generated table dispatches 57/59 M0 names. Sim comparison and saved-result inspection have executable paths. | BD-301/305/313/314/321/329/346. A fresh agent must discover, submit, recover and explain a wedge job from robot-docs alone. Challenge role, world, envelope, help, refusal details and machine output on the same binary. |
| 4. Contain authority | Partial. [Authorization](../crates/fforest-core/src/authz), ledger replay and adapter refusals exist. A supplied role or clock is weak evidence of who acted when. | BD-398/406/410/411/419. Require process isolation, signed digest and version, aggregate ceiling checks and exactly-once reconciliation. Reject a split order, a reused Sim receipt and a changed plan. No Real mandate through M4. |
| 5. Admit licensed public evidence | Partial. Week-1 capture, CAS, quarantine, custody and offline bootstrap have fixtures. There are zero active Week-1 rows, sources or resolvers here. | BD-099/103/104/109/114–116/119/179/331. Verify independently selected release membership, permitted uses, notices, protected payload isolation and actual forecast availability. Refuse changed terms even with unchanged bytes. |
| 6. Contribute wood properties upstream | Partial foundations. Six WP-14 originals are closed. Lift and card machinery cannot establish upstream adoption. | BD-448–453/458/467. Reproduce material oracles and moisture conversions through an actual product. Require accepted packs, or execute the registered downstream fallback. |

**Follow the journeys in the order they can change a decision.**

1. **D, data steward, M0** — run LDAF mirror → quarantine → build → verify → licence check.
   Prove the agent's promotion refuses 330 without an exchange write, then use the authorized
   role on the same bytes. Require `ldaf_calibration_refused` (181, exit 3, unchanged fit state).
   The empty active roster stops this path early. The named consumer test was absent from market.
2. **B, researcher, M1** — discovery, compile/check, budget, quote and sealed confirmation must
   share one policy identity. Plant 613 for inadequate funds, 627 for a moved head and 610
   before release. Retry must reuse the job and spend. The command family is unavailable.
3. **A, operator, M2** — import tickets, reconcile, recommend under Shadow and refuse execution
   (329). In Sim, exceed the ceiling (313), lose an acknowledgement and prove safe recovery
   (315/328). Deliver one inspected decision and amendment. Examples exercise only paths within it.
4. **C, owner, M2** — inspect the same packet in the human process, demonstrate OS denial
   from the agent, then force fresh ratification beyond tolerance (310). A CLI denial alone
   cannot supply that evidence. No complete signed handoff was found.

### What the tracker and the gates really count

The original **814** issues comprised 624 plan tasks, 169 extensions and 21 epics.
629 were open, five in progress, one blocked and 179 closed. Of those closures, **35/624**
were original (29 WP-00, six WP-14) and 144 extensions. Rehashing the 173 cited output
artifacts matched their names. All six gate references had files. That tests retention.
It does not replay or requalify the results. The live graph had 2,505 blocking edges.
The generated plan separately reproduced 624 tasks and 2,156 edges with zero cycles.
All 624 acceptance statements still appear in their tasks. Eight direct edges have documented
owner removals (023–026 and 440–442 to 021, 446 to 270). All 131 gate owners have a blocking
path to their own exit. Their rows map to 124 open, one in progress and six closed.

The table joins literal IDs in the roster and [registry](../registries/gates.toml), then
counts milestone run slots, exported records and transitive `blocks` ancestors of each exit
(excluding the exit). Ancestors overlap. These are neither elapsed-time estimates nor a
weighted percentage of completion.

| Exit | Planned rows | Exact definitions | Run slots | Exports | Unfinished / all ancestors |
|---|---:|---:|---:|---:|---:|
| M0 · BD-330 | 24 | 23 | 12 | 6 | 159 / 202 |
| M1 · BD-349 | 39 | 33 | 2 | 0 | 318 / 361 |
| M2 · BD-348 | 38 | 35 | 0 | 0 | 473 / 516 |
| M3 · BD-499 | 18 | 14 | 0 | 0 | 540 / 583 |
| M4 · BD-529 | 12 | 12 | 0 | 0 | 594 / 637 |

The six M0 Pass exports are SCOPE-01, REG-01, CONTRACT-01, LAYER-01, LIFT-01 and SUB-02.
[Gate closure](../crates/xtask/src/gates.rs) can inspect only registered slots. The missing
M0 definition is **GATE-WEDGE-01**. Reconcile the remaining literal misses before scheduling
their owners. At M1 they are AGENT-01, CLAIM-02, GYM-NULL-01, GYM-RESTORE-01, REG-KA-01 and
SUP-01. At M2 they are FIELD-04 and SCHED-CHECK-01/SCHED-SOLVE-01. At M3 they are AGENT-01
and FIELD-01…03. Repeated milestones and aliases require explicit scope checks. GYM-RESTORE and GYM-NULL
map to CAL-01 and CAL-02, FIELD-04 to EFFECT-01. Count DEC-04 under ACCT-02 once. Do not add empty registrations to improve the totals.

### How to advance the exits

The baseline `bv` view returned 25 actionable entries. Those were 21 epics and four active
tasks. `br ready` had no unclaimed leaf. The blocked pin review also had no unresolved
predecessor, but still required a decision. No additional top-level §4 goal lacks a task.
**Finishing the original queue is insufficient** to guarantee a decision. A release may
never be observed, a trial may fail, a licence may prevent sharing, a partner may decline,
and a gate may correctly select its fallback. The three gaps found here were specific
acceptance cases between components whose individual tests could all pass.

| Priority and scope | Work to run in dependency order | Acceptance or reason to stop |
|---|---|---|
| Critical, WP-00, externally constrained | BD-021 → 029. The former reaches 607 unfinished descendants, the latter 606. [Hosts](../registries/hosts.toml) has one local Mac and zero build rows. Owner registers the second role. Run dsr on the same candidate on both hosts. | Compare verified receipts and the merged result, including a planted failure. An RCH compilation on a remote machine is insufficient. Preserve the owner-set registry and ADR-SCOPE-05. |
| Critical, WP-03, independent of 021 at intake | BD-115 has 494 unfinished descendants, overlapping the above. Obtain reviewed selections, expected releases, contact identity, role and custody. Preserve raw bytes and original observations now. Leave parsing to admission. | Rehash the selected objects offline. Distinguish missing, pending, redacted, prohibited and changed terms. Keep protected bytes out of reports. Use the real firewall before BD-114. |
| Critical, WP-01/02/03/08 | Close the unit, time and support checks (053–055), replay and anchor (077–079), data guards (090–109), oracle capture (270–271) and bootstrap (116/119). | Vary one basis, witness, effective user or committed byte at a time. Recover from append and anchor crashes independently. Reconstruct the same admitted cut, including missing releases. Reject the wrong world. |
| Critical, WP-03/10, deadline | BD-114 still has 94/130 ancestors unfinished. It needs 099, 101–104 and 109 directly. Pretest 271, pinned queries and the roster. 179 requires 114 and 271. **331 is due within two weeks of 114** and also requires 179 and 270. | Compute BET-5 below on the original timestamps. Do not move the close to buy time. Record the decision and exact unmet conditions before committing to a region. |
| Critical, WP-04/05/06 | BD-128/135/141 validate terrain, support, seasonal routes and conservation. 156/157/162/168/172–177 qualify growth. 201/212/223 join harvest, delivery and owner value. | Use independent roll-forward, recovery, held-out skill versus null, downed roads, buyer limits and costs. Reject a portfolio that cannot fund the first bill even if end cash is positive. |
| Critical, WP-07/08/09/10 | 332–335 bind the admitted basket. 338/340/342 lock competitors and confirmation, 345 fixes the forecast, 346 exercises the agent. At 347 use `ff-wp-10-o5t.5` after 141/186/342/345. Then test the M1 exit 349. | Split two futures after an identical cut. Require identical pre-cut decisions and baselines, independent terminal accounting and the same receipts after replay. No evidence of later outcomes may affect the early path. A paired result remains conditional on its response family. |
| Critical before scale, WP-11/12/13 | On FS-1's 100k acres and 30 years, check 360/363/369 bounds, 375–379 mill balances and 383–389 tails, then authority and campaigns 398–419/420–437. | Cross-check schedule feasibility, binding obligations, legal constraints and matched Shadow weeks. Separate public resolution from the Sim verdict. A toy campaign cannot quantify either. |
| Major, WP-14/17/15 | Qualify cards independently. At 670/673/676/679/681–682/689 hold out OR/WA and BC separately. At 470/473/482–498 join FS-2 terrain, carbon, field and sealing. | Reconcile stocks and reversals, replay offline conflicts and refuse missing consent. A Southern fit has no western transfer proof. Keep counterfactual carbon labelled. |
| Major, WP-16 | 500 isolates FA. 507–508/513/517/522–524 must reconcile cash, company close, nine QoE checks, covenants and capital through FS-3. | Replay selective payment and amended ledgers. Demand conservation across the bridge, segment and books. An invoice example is one input to that test. |
| Critical for use, WP-18/19, separate WP-20 | Independently recompute owner net on ≥3 public FIA stands, 600–605. Compare brief with workbench by tier, 606–611. At 620–623/634 verify actual agreements and dates. Keep 635–647 and dependent A–J experiments separate. | Record rejection as well as acceptance, comprehension, owner time and expired rights. No signature, measurement or expansion result can be inferred from passing software tests. |

**Proof obligations for the eight bets.** All remain open.

- **BET-5 comes first.** Bind effective release, volume edition and TX EXPGROW EVALID.
  Require ≥20 distinct planted loblolly county clusters and ≥200 eligible remeasured pairs.
  Check the two expected TTPT issues. At least one must have ≤50% redaction and publication
  must continue. Do not count a pending release as suppression. TX failure leads to declared
  Gulf South pooling, LA-only failure to East TX. Suspension or >50% in both freezes Replay
  pricing under §33.10. Keep unset LA thresholds visible. An absent receipt is inconclusive.
- **BET-1/2.** Run the §27 known answers, refuse each reachable exploit and foil 20/20,
  and promote the planted $14.747/ac gain in ≥13/20 independent campaigns. If ≥11/20
  misspecification challenges lose to BL-2, restrict the result to the family. A failing
  positive control invalidates the promotion experiment even when a policy looks profitable.
- **BET-3/4.** Test independent robot-docs use without a breach at M1 and M3. For a
  prospective skill claim require witnessed registration, raw settled-sale sample size,
  archive admission and the prespecified crossing. Report descriptive scores if the lanes
  fail admission by M4. In [the forecast adapter](../crates/fforest-cli/src/handlers/forecast.rs),
  environment-supplied time can carry a Mirror label without a receipt. `ff-wp-08-w8c.5–6`
  must challenge time and principal independently before credit. Check immutable baselines,
  revised releases, voids and missed issues across restart.
- **BET-6/7/8.** At BD-263 apply futility first and require all eight bounded lower limits
  strictly above zero. At two 12-week windows or M2 apply the defined card fallback if the
  pack conditions fail. At 418 price 12 independent matched Shadow weeks including owner
  time. Target annual ratio ≤0.5. A certified lower bound above one kills that cost claim.

**Performance remains a measurement task.** At BD-157 require ≤100 ns per record-year,
≤2 µs per bucked stem, ≤4.68 s per table, ≤32 B and ≤120 s per slice. Re-time the real
DP at 886. At 262 require ≤27.23 core-hours end to end on the fixed 475-cluster workload
(C=4, A=6, Hmax=43). Reproduce on the reference host with workload and memory recorded.
The [historical spawn benchmark](#performance-evidence) has 20 batch observations and
overlapping spans. Neither that measurement nor the elapsed time of debug tests bounds a campaign.

### What changed in this review

1. **Make the record mean what it says.** `ff-wp-03-bmd.8` and `.9` cover the
   [Week-1 builder](../ingest/crates/fforest-ingest/src/mirror/subexit.rs) and
   [disk replay](../e2e/data_week1_replay.py). The generic parser accepts an inactive
   registry. At the handoff, zero captures plus zero pending previously satisfied the
   partition identity, and looking snapshots up without consuming them let extras disappear.
   Require a nonempty partition, equal vintage and exact snapshot membership for captured
   stream releases. Preserve 218 for inconsistent input and 267 for missing evidence.
   The fixture supplies a test firewall verdict and test UID. It cannot authenticate either.
2. **Derive the expected set independently.** Even exact coverage of caller-supplied keys
   can be empty. Of 23 commented [draft rows](../registries/m0_week1_mirror.toml), only
   `ldaf.quarterly` matches a default stream key literally. Compare `tamu.ttpt` with
   `tx.ttpt.quarterly` and `bls.ppi_wpu0811` with `bls.wpu0811`. WA and BC also differ.
   Require an explicit GA FIA release binding. `ff-wp-03-bmd.10` → `.11` must resolve
   reviewed names and prove that equal bytes from two releases cannot hide a missing
   observation. Change a future release and reconstruct the original forecast after restart.
   Do not infer equivalence or populate the roster from comments.
3. **Test whether the deadline can be met.** `ff-wp-10-o5t.8` → `.9` rehearse all seven
   wedge steps with a tiny frozen database and expected issue list. Test 19/20/21 counties,
   199/200/201 pairs, exactly half suppressed, a repeated plot, wrong state or edition,
   a pending issue, day 14 and the first instant outside. Preserve the original clock on
   retry. This is useful before live inputs arrive. It cannot start the clock or record a gate.

Two expansions changed the question from validating one record to checking its population,
then to checking the decision deadline. Four passes tightened missing and ambiguous
bindings, independent expectations and timing, failure and restart controls. A further
comparison with the live tasks exposed three details. BD-114 now keeps the SHA-256 of
the canonical record and uses BLAKE3 of the retained bytes for its close reason. BD-109
must prove each filter actually ran its expected control and test a clean envelope as
well as a planted leak. The roster pair must challenge a swapped receipt source, altered
receipt digest and missing hold even with unchanged content. The current builder trusts
that provenance from the caller. Each implementation has a separate test task.
The rehearsals can run without production credentials. Neither blocks nor substitutes for
the existing live obligations. Pick up the mapping and timing work in parallel.

### Reproduction and limits

- The [two remote runs](../docs/delivery/artifacts/a96dd903edace22a5c8a4e2d3e0bb688142c426e84995aa057b134a992fd46d6)
  exercised the same clean baseline tree with `cargo test -j 2 --locked`, test debug information
  and incremental compilation disabled, library and test targets, and no fail-fast. Main excluding
  xtask passed 4,039 with 51 ignored across 151 summaries. Both 1,000-seed crash protocols passed.
  Ingest passed 452 with one ignored across four summaries. Both commands exited zero with
  terminal acknowledgement. Ignored controls include a second-account access check, promoted
  landbase and FVS data, and explicit gate runners. The total of 4,491 passes excludes this
  review's changes, doctests and release qualification.
- The [baseline inventory and test names](../docs/delivery/artifacts/a5dcd4385cc48910824b6fd28fd08921aa78061805374977c1592144f1358d17)
  retain all 131 roster joins and the offline step verdicts. Within that main run, RCH job
  `30155592936986537` passed **135/135** across five CLI groups. Those are 53 library,
  4 decision, 56 forest, 7 M0 verb and 15 read-surface tests. They exercise saved
  projections, credit before loading, treatment changes, shared limits, survey budgets
  and refusal behavior. A single successful invocation cannot establish all the operating
  roles or the real data path.
- The [example index](../docs/delivery/artifacts/56f981f898627442f29c524ecb9e5ea59ecb005097528da968d4446e497430d1)
  resolves all 107 README `--example` mentions to 41 distinct source targets. In the
  earlier main run, `episode_value` passed 58/58 and `forest_stand` passed 28/28. These
  groups count within the 4,039, separately from the 135 above. The [embedded tests](../crates/fforest-cli/examples/episode_value.rs#L891)
  run the settled case twice and verify hold at 274 cents, overlap at 275 and 294,
  harvest at 295. The CLI subtree matches between `ed74d05` and `de3a344`. The separate
  `episode_value --settled 230` shell invocation timed out before remote Cargo started.
  Target discovery does not prove every README command was exercised.
- Use `python3 -I planning/tools/m0_inventory.py`. The 57 dispatched leaves comprise
  6 claim, 12 data, 4 forecast, 9 forest, 10 ledger, 9 substrate and 7 units. By declared
  kind there are 41 reads, two explanations, five administrative, two prepare and seven
  commit paths. Eight ingest calls may retain results. Corpus build and notice can write
  files. Inspect side effects independently of kind. Drift record and lift verify are locked,
  as are all 11 M1 names and one M2 name. The M0 allowlist's implemented set is empty.
- The Rust syntax search found no `todo!` or `unimplemented!` calls. The more informative
  negative controls are executable. [Sub-exit](../e2e/data_week1_subexit.sh) returned 8 with
  **14/14 blocked**, [wedge](../e2e/wedge_data_sufficiency.sh) returned 8 with **7/7 blocked**.
  Both emit fixed blocks. Even providing the two paths in [the firewall](../e2e/data_gate01.sh)
  leaves four real counters blocked. Its Cargo step also needs a nonzero selection check.
  This is a risk in the driver, with no observed false pass claimed here.
- Offline, `python3 -BI -m unittest discover -s tools/week1` passed 90/90, and the
  `test_m0_inventory.py` suite passed 10/10. In scratch, `bash e2e/data_week1_capture.sh`
  passed 13/13 loopback cases and `bash e2e/data_bootchain.sh` passed 11/11.
  The unprivileged `tools/week1/capture.py --manifest registries/m0_week1_mirror.toml --verify-only`
  refused 330, exit 7. No retrieval or promotion was authorized or attempted against live data.
- `planning/tools/verify_all.py` returned 8. Assembly, cross-references, types, task generation
  and ownership were clean. Only `r6_P5_checks.py` reported drift. Both FF-SIM-00 and FF-FA-00
  pins resolve with the expected trees, but local remote-tracking branches now contain them.
  Keep the dated observation and the immutable object checks distinct. The existing
  `ff-wp-00-a5b.1` → `.2` owns that decision and its regression tests. No check was relaxed.

### After the Week-1 repair

The source, inventory and review landed together at `3573c3e1b62b96bb8f88aaed2e8e525637fec76a`.
The [focused RCH result](../docs/delivery/artifacts/8aadf22c54011f063cb25c174a490e27e50b1ba8a70f9ac0388bb20ca81ce5d2)
on that exact tree closed `ff-wp-03-bmd.8` and `.9`. All **24/24** sub-exit tests passed,
390 filtered, none ignored. A failed first attempt left no file. The clean record survived
unlisted, pending and missing snapshot rewrites. A second process rebuilt the inputs in
reverse order and produced identical bytes. The log checker accepted all six transitions
and rejected 11 mutations of that log. The attempted pre-fix regression run stopped during
source transfer, so the earlier defect assessment rests on source inspection.

The updated tracker has 820 issues, 181 closed, 633 open, five active and one blocked.
The B3 check reports zero problems across 799 tasks and 21 epics. The dependency check
reports zero cycles. All three bv views loaded 820 issues. Of 27 actionable entries, only
**two** are unclaimed ready tasks, `ff-wp-03-bmd.10` and `ff-wp-10-o5t.8`.
The original 35 closures and all five milestone counts above remain unchanged.
The targeted test does not requalify the two workspaces or substitute for the static
xtask checks, dsr receipts, or the live gate.

## Follow the early timber payment through settlement, 2026-12-17

- [x] **ff-wp-07-i05.38** Add `--settle-through` to both payment
  selectors in `5ab0a8d`. Keep the existing stop at the early receipt
  when omitted. Reject a date before that receipt or beyond day 730.
- [x] Track each outstanding invoice, available credit and the cash
  lead in cent-days. Leave undated balances open. Keep prior principal
  and hold releases out of timber receipts.
- [x] Compare 1,572 shared-limit cases and 103,576 three-delivery
  calendars. Check 155,844 events, including 54,036 that only free
  credit. Replay 16 shared-limit cases in the pinned FA model.
- [x] [Replay the journals](../docs/delivery/artifacts/1a92f75d8ec662a6ff44c92f48fbf4958f75a553385ad22fd08b741d19a1a69a)
  from the original sale hashes. Confirm every application, retry,
  open item and prior balance. The day-30 payment of $2,400 leaves
  $2,400 for day 61. The three-mill payment of $4,038 leaves $5,562
  over four invoices. Both reach zero with no duplicate sale.
- [x] Keep $2,400 open when stopping on day 60. Test a same-day
  payment before scheduled collections and a wait without a book.
  Verify each report after removing the book and match the 12
  returned files to the two complete examples.
- [x] **ff-wp-07-i05.39** Add `--verify-proof` in `af98a15`. Supply
  the trusted result and verifier separately. Require the intermediate
  balance whenever a later receipt posts.
- [x] [Retain four replayable exports](../docs/delivery/artifacts/af5bffb5303492dcea46bff8a524feba7453afcd782b76b8bd6c92196d6cc7e0).
  Check 10 balances with the installed verifier and an empty PATH.
  Require all 74 invalid handoffs to fail without changing inputs.
  The fixtures cover Sim reports only. Company opening balances,
  real collections and approvals remain under **ff-wp-16-tcb.15**.

## Choose how much to collect by a dispatch deadline, 2026-12-16

- [x] **ff-wp-07-i05.35** Bound each pair's feasible whole tonnes by
  mill capacity, shared credit, outstanding invoices and dated bills.
  Compare the minimum against 1,500 enumerated cases, 252 feasible.
- [x] Reprice failed splits using adjacent winning and losing loads.
  Restore full bid capacities for the automatic choice. Require a
  single payment across all four outcomes with no further collection.
- [x] **ff-wp-07-i05.36** Choose the earliest least payment. Preserve
  the source statement and the named conditional invoice applications.
  Avoid opening a book for a ready, waiting or unavailable decision.
- [x] Fix the missing `--by-day` error caught by the first native run
  and check a distinct reason for each invalid selection in `3a716c0`.
- [x] **ff-wp-07-i05.37** [Run four offline tests twice](../docs/delivery/artifacts/fec749546ad10b43407b27bc8131762011adb9c9ce096492585ab460ce740426).
  Compare all 550,760 phases of 2,156 calendars and check same-day
  ties. Verify 15 CLI refusals and nine valid dates. Catch the old
  parser error, late tie choice and missed-bill fault twice each.
- [x] [Verify both collections on the corrected commit](../docs/delivery/artifacts/cd54a9fd103fa473d36c8d1d18999d9d8b7ca2ab3ca5a5d8c93fd7f7d353ec97).
  The $3,600 split failed two closures. Collect $1,638 apiece from P
  and Q and $762 from R. Both fast mills need 1,746 tonnes when paired
  with C. Moving one tonne changes the lower margin from 13 cents to
  −17 cents. Exclude $4,037.99 and verify $5,562 left open.
- [x] In the two-mill case, check P's scheduled $4,800 before Q's
  conditional $2,400 on day 30. Verify $2,400 open through day 60.
  Wait through day 61 with no early payment, journal calls or exports.
- [x] Remove both scratch books, verify the four saved balances and
  eight file hashes, then close .35 and .36. Leave **ff-wp-16-tcb.16**
  open for company inputs, authority, waiting costs and observed review.

## Collect once before a possible mill closure, 2026-12-16

- [x] **ff-wp-07-i05.33** Check each debtor's highest credit need and
  the largest cash need across the full dispatch and every single
  closure. Match 9,216 menus against nine payment splits apiece.
- [x] Reapply the same partial receipts to every dispatch through FA.
  Show the automatic choices on restored capacities. Check the extra
  cash when only a slow mill remains. Withhold the offer if a fallback
  loses to holding or a first-cut bill has already been missed.
- [x] Reconcile $4,800 across two buyers versus $2,400 on a shared line.
  Check the $6,000 cash requirement and day 61 with no early payment.
  Compare deadline windows with 550,760 phases on 2,156 calendars.
- [x] **ff-wp-07-i05.34** Compare the credit bound for every surviving
  pair to 1,200 exhaustive small instances, including 319 feasible ones.
  Score the coordinated loads with no additional collection available.
- [x] Verify three $1,200 payments and a 1,600 tonne load per surviving
  mill. Keep the original loads when a later payment defeats the cheaper
  plan in two closures. Show the unresolved gap to the lower bound.
- [x] [Rehearse both collections in separate FA books](../docs/delivery/artifacts/8334361817ecb6b6c92e6b4d9f6b19c44e7d2c68c169b8d987c24fa5fc4d37ec).
  On `8e4543c`, both opening balances were $9,600. The remaining
  receivables were $4,800 and $6,000. Check the four exported balances
  after removing the books, the altered reports and all eight file hashes.
  Keep **ff-wp-16-tcb.16** open for actual company inputs and permissions.

## Collect before the next Sim cut, 2026-12-16

- [x] **ff-wp-07-i05.26** Check open timber invoices by debtor at issue,
  after same-day receipts and at each later collection. Exclude holdbacks,
  old debt and paid items. Check bills before same-day receipts.
- [x] Compare the fixed-load payment against 5,184 exhaustive cases.
  Reproduce the day-one penny without changing the scheduled day 61.
- [x] **ff-wp-07-i05.27** Apply the money to named invoices in FA, rerun
  mill selection and compare both closures. The [native results](../docs/delivery/artifacts/c787dfa97f2d6797187b0541d520b6d96e540cd47cff3964c1d4beadcd1641af)
  show 800 tonnes rerouted and a separate $8,556.50 harvest threshold.
- [x] **ff-wp-07-i05.28** [Rehearse the conditional receipt through the FA executable](../docs/delivery/artifacts/75b9a1e04df4e6d749d01b2bb598b794de6dd5e3da43a67b9efecaef1c04d9ec).
  Verify both exported balances after discarding the book. Check the
  $5,999.99 remaining receivable, repeat commits and four unavailable
  targets. Leave company authority and genuine receipts open.
- [x] **ff-wp-07-i05.29** [Find the least payment across whole-tonne mixes](../docs/delivery/artifacts/5ff604ab427e231398ef93d7fd0a8f13ea6cb6bfa2286663125ffd48b2af70f9).
  Check 600 exhaustive cases, all 3,201 splits around $8,050, three mill
  closures and a slower automatic allocation. Verify the $350 saving and
  $1,550 remaining receivable in a disposable journal. Holding still wins.
- [x] **ff-wp-07-i05.30** Check every bill before same-day receipts and
  cap each buyer at its own open timber principal. Keep the original
  limits, sale identity and unconditioned choices unchanged.
- [x] Compare 25,326 three-mill assignments and 3,201 two-mill splits
  at two budgets each. At $7,917.99 the lower bound is −17¢. At $7,918
  it is +75¢ with 2,959 tonnes to A and 241 to B.
- [x] **ff-wp-07-i05.31** Reconcile the [first winning split and payment](../docs/delivery/artifacts/bc4d1325cca209b6fc69fb0c0c78306a4a4ae5b421635a2b06ca0002a7d17a82)
  against FA. Check $4,800 and $3,118 applied, $1,682 still open, the
  $482 gap after automatic reselection, and both exported balances
  after removing the disposable book.
- [x] Check day-one availability of a different funded split when
  automatic selection would wait until day 61. Reject eight altered
  comparisons and keep disputed and older principal out of cash.
- [x] **ff-wp-07-i05.32** Price the deadline between ledger events.
  Check both day-one phases, day 60 versus 61 and the last day before
  the day-365 bill. A day-730 collection cannot erase that shortfall.
  Reject six malformed days and an application after the deadline.
- [x] [Rehearse the day-60 payment](../docs/delivery/artifacts/adf019feeb9b1972e079e282a2b446eb768b7ef0bd759b5bd7b6348918aeeb83)
  and verify both exported balances after the book is removed.
  Compare the windows with a day-by-day calculation and check the
  F5 test map. Keep live permissions and waiting costs with .16.

## Trace a timber invoice to the next buyer decision, 2026-12-14

- [x] Compare FA candidate and newer source behavior, attach the per-operation
  check to BD-751 and BD-502, and preserve the original pin and capability keys.
- [x] Reproduce the four matching population cases and the two distinct mill
  choices in the [settlement analysis](capital/settlement/MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md).
- [x] **ff-wp-06-fyq.3** exposes the source events and checks native FA gross
  columns, both sides of applied advances, unpaid principal, held amounts,
  wrong dates and invoice swaps. [Final native rerun](../docs/delivery/artifacts/3e46fad96b29a967c543c27e5301f67d95ec0001f2091031bb5f6c26573a7e58)
  and [stand regression](../docs/delivery/artifacts/316924063157c704311757f7ae8848c9cc47778ad05d4400f5f73d152437f1ba).
- [x] **ff-wp-07-i05.11** applies supplied debtor caps before custody and scoring.
  With all mills open, shared exposure changed harvest to hold. Collection before
  delivery restored harvest. [Retained run](../docs/delivery/artifacts/806df364f2da1e0e6f3853d9cda89a616c01a8ec04a83fcf92002e3060b6edfb).
- [x] **ff-wp-07-i05.10** independently counts the physical sources before export.
  [Sim exit coverage](../docs/delivery/artifacts/8217a6aa4c857aae1d4a973d67299b57675a64778109991fd285cb3fabe6d418)
  includes a load missing from both the summary and the declaration.
- [ ] **ff-wp-16-tcb.14** checks the whole feed window on the admitted revision.
- [ ] **ff-wp-16-tcb.15** reconciles opening and intervening exposure per debtor.
- [ ] **ff-wp-16-tcb.16** compares collecting, waiting and rerouting with all
  mandatory reviews preserved. Use `br list --all --label settlement-controls --json`
  for the six tasks and 36 individual checks.

## Fund the property and connect the next company close, 2026-12-14

- [x] Trace the Sim and company boundaries at fe22194, map the existing Beads and
  independently check the funding, timing and decision-card examples.
- [x] Rank the proposals and record the [decision and rejection tests](capital/MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md).
- [x] Create and check 20 open tasks with 120 checklist items under the existing epics.
  Use `br list --label capital-feedback --limit 0 --json` for the complete working list.
  Implementation status lives in Beads.
- [x] **ff-wp-05-5uf.33–.34** replay dated property cash and freeze visible settlements.
- [x] **ff-wp-05-5uf.35–.38** cover funded search, forced plan repair, ownership
  comparisons and attribution of price, volume and timing differences.
- [x] **ff-wp-05-5uf.39** [checks Sim choices against FA money and exhaustive replay](../docs/delivery/artifacts/5cbf404c6654f4ee2e392b9c9f2076500fe9fcf8be2a9b1c17f39072dc100bcb).
- [ ] Company integration uses **ff-wp-16-tcb.1** through **.8** for the certified opening,
  commitments, rates, debt calendar, program choices, stress, selector identity and two closes.
- [ ] **ff-wp-16-tcb.9** through **.13** test assisted review and its cost. The optional
  recomputation trial (.12) can fail without blocking the reviewer trial.

## Reprice the next stand using settled amounts, 2026-12-14

- [x] Verify the dependency graph, read the money and Sim boundaries
  and start **ff-wp-05-5uf.32** after .31.
- [x] Check scoped observations against FA revision, unit, canonical
  amount, unique IDs, direction, activity, quantity and product.
- [x] Pool by physical exposure. Show forecast at the old rate,
  settled amount, difference and once-rounded rate per activity.
- [x] Revalue both saved alternatives and both matched posterior arms.
  Compare cash needs and rankings, preserving stock marks and weights.
- [x] Exercise malformed files, rounding, uneven exposures, order,
  overflow, output replay, unchanged files and legacy invocations.
- [x] Run native pinned FA in isolation to supply the observations,
  check pooled rates and reconcile the new settlements and reserve.
- [x] Feed the updated rates into shared harvest capacity planning.
  Price the prior mix and the optimal new mix at the same updated rates.
  Hold paths, stock and product limits fixed. Reject stale assignments.
- [x] Prove a changed prescription with a binding cap, an unchanged mix
  where changing is impossible and no gain claim when infeasible.
- [x] Run lint, tests, executable regressions and static checks. Document
  a reproducible example, retain results and verify tracker and hashes.
- [x] At `7191278` job `30152259505493481` passed the four focused
  stand tests and job `30152259505493491` passed 21 static checks.
- [x] At `a111de4` job `30152259505493505` found a borrow spanning
  mutations in the new market test. Scope the test closure parameters
  to each call. Add a reverse price shock and force the old mix with a
  product floor as an independent check of the two effects.
- [x] Native FA replay on `a111de4`, job `30152259505493500`. Check
  six amounts, four rates, two half-cent ties and four direct replays.
  Thin minus hold moved from −$70.79/ac to +$46.62/ac. Cash gap fell
  from $20/ac to zero. At a 300 ft³ cap the optimizer switched only
  S1, worth $10.37. Zero capacity preserved both holds. A Sawlog
  minimum made the 300 ft³ case infeasible. Both stores stayed intact.
- [x] At `81613e8`, static job `30152259505493522` passed all 21
  checks. Job `30152259505493527` passed strict Clippy and the six
  focused feedback tests. Verify the final line wrap of the CLI usage
  diagnostic matches rustfmt output for that tested source byte for byte.
- [x] [Retain the executable results](../docs/delivery/artifacts/66d21e5c5f1020291331d2c04affbfb1e417a0ca4a6799ce08f179819deff265)
  after job `30152259505493527` passed 1,374 all-target tests
  (186 CLI, 462 gym, 726 market), six focused and 24 repeated tests.
  Verify the six new cases by name because a broad feedback search
  also matches an existing gym test. Both old reports, 3,650 prices
  and survey checks matched. Recovered all admitted jobs, including
  four disk refusals. No local Cargo fallback.
- [x] Close .32. B3 passed with 740 rows, 122 closed, no cycles,
  no other ready tasks and all 739 earlier rows unchanged. All 140
  artifact hashes match. Sim sensitivity only. The M1 FA executable
  probe and M4 company bridge still require their own evidence.

## Cash available before harvest, 2026-12-14

- [x] Start **ff-wp-05-5uf.31**. Trace saved and posterior pricing,
  dated receipts, costs, terminal marks and the hard-coded USD scale.
- [x] Bind pricing to the three digest-checked FA tables at `b91345bc`.
  Use USD version 0 only, with the immutable cent scale.
- [x] Compute reserve needs on the same undiscounted settlement lines.
  Show peak funding with costs first and with same-day netting.
  Identify the first uncovered payment and reconcile closing cash.
- [x] Compare both arms under the same draw weights. Report the
  expected shortage, 95th percentile and worst required reserve,
  exposure on either or both arms and any risk below one displayed ppm.
- [x] Add --cash-reserve to both stand commands. Check legacy output,
  malformed inputs, exact boundaries, empty flows and terminal marks.
- [x] Cross-check the executable results with FA arithmetic outside
  both Forestry workspaces. Verify store hashes and retain the evidence.
- [x] At `f475599` native FA `b91345bc` matched all 42 payment and
  35 date comparisons across seven cash amounts and two alternatives.
  Job `30152259505493184` detected the planted one-cent change and
  preserved the store. The [example](../README.md#can-i-pay-the-thinning-crew-before-the-buyer-pays-me)
  needs $80/ac for thinning or $24/ac to hold when costs are due first.
- [x] Correct the temporary posterior verifier after a capture header
  caused a syntax error in job `30152259505493209`. Preflight the
  parser. Job `30152259505493267` matched 512 positive-mass pairs for
  each of two Sim cruises and seven opening amounts including the
  one-cent boundary. Ten invalid requests refused. Store hashes matched.
- [x] Verify the whole test harness and product at `f475599` with 21
  static checks in job `30152259505493196`. No FA package in the graph.
- [x] Job `30152259505493156` passed the Rust tests then caught a
  changed diagnostic for conflicting price ranges in the executable.
  Restore the old diagnostic and add an exact regression in `5c54269`.
- [x] Job `30152259505493358` passed strict Clippy, all 1,368 tests
  across market, CLI and gym, 19 repeats and four focused checks.
  Reuse the original verification script unchanged. Both legacy
  reports, 3,650 price checks and survey calculations matched.
- [x] [Retain results and close .31](../docs/delivery/artifacts/5fb4c9eb5a5d17e70d139b758e7fad2d1ffa81546005b464804a4d3b17fea472).
  All 139 hashes matched. B3 passed with 739 rows, 121 closed, none
  ready and no cycles. Sim only. No real book or executable admission.

## Unblock the first development dependencies, 2026-12-14

- [x] Confirm clean `e10c8b2`, no ready tasks or cycles, existing
  **ff-bd-021-6mo** in progress, no registered build host or dsr
  project. Check the two December 3 rulings and their prerequisites.
- [x] Run the actual BD-021 script under RCH against tracked source,
  including its history and exact tracker. Capture both failure logs.
- [x] Diagnose the failed workspace step on the two independent
  checkouts. In jobs `30152259505490817` and `30152259505490818`,
  all 18 failures in 56 forest verbs reported 245. Cargo placed the
  temporary ledger on ZFS despite checkout targets on ext4. Stopped
  both red runs. No receipt. No edge changes.
- [x] Start **ff-wp-00-a5b.7**. Anchor the main test target and build
  directories under the checkout. Keep the canonical build, planted
  cases and ingest separate. Add a test covering every step.
- [x] Recheck both fixtures on `7354e5f` after correcting a transfer
  that stopped before the source checkout in `30152259505490844`.
  Jobs `30152259505490845` and `30152259505490846` each passed 56/56
  forest verbs including the 18 original failures. Their test paths
  are on ext4. Job `30152259505490848` passed 21/21 static and 40/40
  CI unit tests and released the worker.
- [x] In both jobs all 18 failures passed by name, with no 245.
  Both 1,000-seed ledger crash protocols passed. The workspace
  then failed one of 1,157 xtask tests. Stopped both failed runs.
  Recovery confirmed release of both jobs.
- [x] Resolve `wp00_declarations_clean` by declaring the two new
  internal build changes as `artifacts:none` in the tracker. Neither
  produces nor consumes a plan format. Keep the test unchanged.
- [x] Job `30152259505490921` passed all 63 artifact and CI tests
  plus 21 static checks on `803aa1a`. Jobs `30152259505490923` and
  `30152259505490924` passed the 18 names again, the ledger protocol
  and 1,157 xtask library tests. Stopped both failed runs after
  the WP-01 integration mismatch below. Verified resource release.
- [x] Close **ff-wp-00-a5b.7** on the repaired workspace.
  Step 23 exited 0 on `7ae26b4`. The `b377503` main test logs match
  all names, outcomes and counts. Both ran 179 test programs with
  5,245 passes, 54 ignored and zero failed or filtered. All 18 prior
  failures passed. Both 1,000-seed ledgers and all 56 forest verbs
  passed. Checked both streams against the worker SHA-256 values.
  [Retained evidence](../docs/delivery/artifacts/b8cd1e9694f41d79e458be6de0a888af67fa8df6516fd35eea54bbd6d47e29f9) covers the workspace step only.
- [x] Mark **ff-bd-029-lw9** in progress for the companion WP-00
  fixture, retaining its BD-021 dependency. Run both on `e10c8b2`.
- [x] The attempted WP-00 dispatch on `7ae26b4` expired before
  admission. No worker, build ID or source transfer. RCH deferred
  acknowledgement on the original request. On the updated tracker at
  `b377503`, job `30152259505491127` verified all five exports and
  closure. Job `30152259505491062` passed CI steps 1–22 on `7ae26b4`.
- [x] Recover both jobs after RCH-E330. On ts1, the first passed
  24 of 25 steps and 17 active fixtures in the last step before its
  monitor became unavailable. Wrapper 137, recovered 120. The second
  reached the protected disk floor during the final fault campaign,
  with 2 of 14 outer steps complete. Recovered 137. Both acknowledged
  and released. No receipt accepted. Updated both original beads.
- [x] Try the revised tree at `08bbecd` on separate ext4 workers.
  Both passed 1,161 library tests and the two ledger protocols,
  then RCH stopped them at its output scan deadline. CI had passed
  22 steps in `30152259505492216`. WP-00 had passed 2 outer steps
  in `30152259505492265`. More than 78 GiB free on each worker,
  more than 86,000 entries in each temporary tree. Recovered both
  exit 137, acknowledged and released. No fixture pass or re-edge.
- [ ] Verify the pre-receive controls. Require all 14 steps and the
  named CI exception before changing any blocked state.
- [ ] Inspect the local and build fixture roles, canonical rebuild,
  clean receipts, forged and missing notes and planted failures.
  Verify all 20 steps or diagnose and correct failures at source.
- [x] Confirm the xtask CI unit tests in `30152259505490848`.
- [ ] Actual host registration, dsr enrollment and real receipts
  require the owner's host configuration regardless of fixture results.
- [ ] Apply the recorded dependency decision only with its qualifying
  evidence. Preserve the BD-029 receipt lineage and BD-330 freeze.
- [x] Recheck after all nine repairs. B3 passed on 738 rows with
  120 closed and 618 unfinished, including four in progress and one
  blocked. Zero ready and no cycles. All 138 artifact hashes matched.
  The 727 unchanged original rows match `e10c8b2` byte for byte.
- [ ] After the host, data, M1 or R6 decisions change, recheck ready
  work. Of 597 unfinished non-epic tasks, 592 depend on BD-021.

## Repeated compilation in the isolated lift checks

- [x] Start **ff-wp-00-a5b.12**. Identify 7,683 and 7,692 seconds
  in the two first planted campaigns. Confirm check-lifts takes over
  200 seconds in individual cases on ts1, mostly on cold targets.
- [x] Keep per-fixture isolation. Cover the ingest workspace and
  embedded golden inputs. L-05 also runs in ordinary check-lifts,
  independently of the active gate milestone. Correct the queued
  comparison's expected count to seven before running it.
- [x] Use the same compilation options for Cargo and the test
  executable path. Leave the workspace and release profiles alone.
- [x] Initial offline comparison failed in `30152259505492125`.
  The partial clone had only fetched L-08. Fetch all 13 pinned
  blobs before starting either measurement. Job `30152259505492147`
  passed on vmi1149989. Cold builds and execution took 549.892 s
  before and 412.933 s after, 24.9% less on this pair. All seven
  lifts verified and both reports matched byte for byte.
- [x] Verify `08bbecd` with 1,161 xtask library passes and 12/12
  lift plus 22/22 gate steps. On ts1 `30152259505492233` passed
  74/74 planted checks. All 61 active negatives were refused,
  both clean controls passed and the five pending fixtures matched.
  One M1 integration test was ignored. Job `30152259505492235`
  passed 21 static checks. All jobs acknowledged and released.
  [Close .12 on those results](../docs/delivery/artifacts/07f0e831ef1378c8f7fc36057475ed2f05c05e93f2eb5f013d006a662de7a810).

## FrankenAccounting in Forestry, 2026-12-14

- [x] Check both lockfiles, source callers, the M0 dependency refusal,
  the M4 allowlist and the two process crossings. Trace BD-500,
  BD-751 and BD-502 through §§25 and 34. Document the
  [booking boundary](../README.md#does-a-simulated-harvest-reach-the-company-books).
- [x] Fetch the named FA remote branch into an empty bare repository.
  On December 14, `refs/heads/main` at `550e1d3d70d628f610ee969c49e86bc3c634c803`
  contained `b91345bc593669140b3b748cac98781b3ece8c92` with the expected
  tree `368682bbdf1024dc279d5e8095302211725dfc11`. Compare all three files
  byte for byte against the pinned commit. All matched. Leave the
  November observations, the owner decision and the lock untouched.
- [x] Compare that candidate with the newer sibling commit `7fbcd6b0`.
  Rounding is unchanged. Eight units and eight conversion laws were
  added. Only short tons, tonnes and cubic metres overlap UA-FA-1.
  This verifies source availability and table contents only. BD-751
  still needs a scratch book, binary and protocol checks under M1.

## Offline checks of partially cached origins

- [x] Start **ff-wp-00-a5b.13**. Reproduce 519 on a blocked Git
  network read after an online L-08 check populated a partial mirror.
- [x] Distinguish failed network reads from observed changes at
  revision, blob and LICENSE lookup. Leave local errors, pinned id
  conflicts, patch mismatches and known drift as refusals.
- [x] Add a filtered Git clone regression for both missing blobs,
  a mismatched blob id with incomplete contents, blocked measurement
  and offline success once both objects have been fetched.
- [x] RCH job `30152259505492703` verified the library and partial
  mirror. Its full replay stopped during the verifier build. Prebuild
  the same locked verifier target in the new checkout before replay.
- [x] On `45b8217` job `30152259505492971` passed 1,162 library tests
  and returned exit 5 with five unchecked and two verified. Fill
  the cache and compare online and offline reports. All seven verified
  and the reports matched byte for byte. All 12 replay and 22 gate
  steps passed. The M1 L-05 test remains ignored.
- [x] Confirm all four money tests and seven GATE-FA-02 fixture steps
  passed in the same run. No registered BD-500 receipt. Verify
  acknowledgement and release. On `31c28a1` all 21 static checks
  passed. [Close .13 with evidence](../docs/delivery/artifacts/25d5efd6b2f6edb9af68718a40cf84154d7e21c8f46eccf8f0d34079574b8a8d).

## Authorization API on 2026-12-14

- [x] Start **ff-wp-01-bcd.2** after both fixtures failed at
  `api_listing_e2e.rs:139`. Compare the old freeze, the current
  2,212-entry public core contract and its authorization subset.
- [x] Confirm all 108 old authorization entries are still present.
  Trace the sole additional re-export `LicenceJoinError::code` to
  `326201b`. Update the parent and module digests and add this method.
- [x] Verify the module block, its own digest and the parent in
  `xtask api-listing --check`. Exercise changed and missing blocks,
  wrong hashes, lookalike modules and references in other signatures.
- [x] The broad runs exposed the fixture failures below. Rerun both
  WP-01 controls, all seven listing unit tests and the live toolchain
  checks on `7ae26b4`. [Close .2 with evidence](../docs/delivery/artifacts/99d3bb1069c38a4d8ec2bb65003fad4fd2556c7b874ecf6cc84e52183b8421b3).
- [x] Complete all ordinary xtask targets in both workspace runs,
  including the 63 active planted controls. Five controls are pending.

## Isolate Cargo fixtures and check the existing M0 binary

- [x] Reproduce shared build output on two same-name packages. In
  `30152259505490981` the path assertion compared a symlink to its
  destination. Compare canonical paths in `30152259505490982`. The
  shared build ran alpha for beta. The scoped build ran both correctly.
- [x] Keep main test stores on the checkout and let Cargo re-evaluate
  the workspace root for nested builds. Update the CI test and docs.
- [x] Start **ff-wp-00-a5b.9**. Trace exit 5 in `ingest_bin_at_m0`
  to a duplicate of the shipped binary. Require M0, check Cargo metadata
  and hash the actual manifest and source on the indexed copy.
- [x] Verify all nine name cases, including five refusals, and the
  planted golden test failure. All passed on `9cc3839`, 519 restored.
  Both older shared builds were retired after reproducing the invalid
  binary reuse. Same-ID recovery confirmed resource release.
- [x] Job `30152259505491031` passed ten tests and failed one.
  Both the workspace layout test and its shell companion expected
  zero ingest binaries. Require exactly the package, target and source
  authorized by the existing M0 entry and retain the forbid check.
- [x] Bind the planted fixture and lift-control build directories to
  their own targets, including verifier dependencies. Keep reusable
  outputs out of the disposable planted checkout.
- [x] Run the corrected layout and build script and all ordinary
  focused cases. Check a wrong target, stored paths and all refusals.
- [x] Keep temporary test repositories outside the source checkout.
  On `9cc3839`, all 22 lift-gate steps passed. Retired this run
  after confirming the two remaining lift fixture failures below.
  Job `30152259505490990` had no complete suite result.
- [x] In job `30152259505491050` a scratch substitution missed the
  binary declaration. Correct that extra negative probe and repeat.
  Job `30152259505491065` on `7ae26b4` passed all 1,159 library tests,
  11 tests in nine integration targets, 12 layout steps and the M1
  wrong-target refusal. Job `30152259505491090` passed 21 static checks,
  refused the renamed binary at M0 and accepted the restored target.
  Both jobs acknowledged and released. [Close .9 with evidence](../docs/delivery/artifacts/b09ee3384ec6a775e5bb62b5f0cac490804f476f27f6a8123ea9d08927283480).
- [x] Check 736 tracker records and 134 artifact hashes after .2,
  .9 and .10. No ready work or cycles. No edge changes.

## Restore the drift fixture's M0 inputs

- [x] Start **ff-wp-00-a5b.10** after `30152259505490971` stopped
  the RePin case with REF-240. Confirm the recorder checks the active
  milestone before recording the lift gate.
- [x] Commit the M0 allowlist with the fixture's gates and stack.
  Keep the real checkout, gate code and every expected result intact.
- [x] On `0dc0c06` check all three GateRecordIds, each omission, repeat behavior,
  drift ordering and refusal controls. Verify milestone mismatch
  still refuses. The explicit mismatch returned 8 with REF-240.
- [x] Retain [all 11 cases and the separate milestone refusal](../docs/delivery/artifacts/378ae650ec67fccb939a6a31bb6875d0abd0d6c1b60d1490e05e35cfce47ce96). Close .10.
- [x] Retry static checks after the hz4 queue timeout on `9cc3839`.
  Job `30152259505491014` passed 21/21 on `433bea2` with release.
  The queued full CI retry on `9cc3839` also expired before admission.
  No local fallback.

## Build the original lift cases on current sources

- [x] Start **ff-wp-00-a5b.11**. Trace the L-04 failure to a missing
  claim manifest and an obsolete hand-written lockfile. Trace the L-03
  fixture's missing inputs to six multiline assurance record embeds.
- [x] Handle whitespace before the path and keep the existing core
  test build. Use the locked main workspace for the verifier, applying
  all fixture patches after copying the sources.
- [x] Exercise all five M0 cases, the three Random123 vectors, replay,
  Bernoulli, drift and unverified-pin cases. Keep L-05 separate.
- [x] On `0dc0c06` job `30152259505491038` passed all 83 cases with
  the same step names, including all four failing cases on `9cc3839`.
  All 12 check-lifts and 22 gate controls passed. L-05 remained ignored.
  Recovered and released. Check 736 B3 records and 135 artifact hashes.
  [Close .11 with evidence](../docs/delivery/artifacts/ede63e001e84498287641d7787942e1616f6a2ab71ea667f9f184032852df35e).

## Growth recovery runtime on 2026-12-14

- [x] Mark **ff-wp-00-a5b.8** in progress. Identify the two slow
  recovery tests from the main workspace step in both fixtures.
- [x] Launch the regular growth library tests on `7354e5f` with two
  threads and two build jobs. Prebuild the shared dependencies, then
  time each package compilation and test run together on `ts1`.
- [x] Compare the two outcomes and names against each other and CI.
  Check debug assertions, overflow checking and full coverage of
  the ordinary suite. No change to ignored qualification tests.
- [x] Require at least 20% lower total time. Job `30152259505490880`
  measured 190.206 s at level 2 against 556.523 s at the original
  setting. Both passed 276 and ignored the same four tests. Names
  and results matched the two CI workspace runs. Adopt level 2 for
  this package's test profile only.
- [x] Job `30152259505490900` on `c882277` took 191.230 s without
  the override and matched all 280 outcomes. Debug assertions remain
  on. Job `30152259505490901` passed 21 static checks. All three jobs
  acknowledged and released. [Retained timings and cases](../docs/delivery/artifacts/5a11da3ff844fed510bfdb7be7a1fc4ee2e9f46ff67ba5fc392db4739ebb3129).
  The measured savings apply to this test workload on this worker.

## Should the owner pay for a second measurement? 2026-12-14

- [x] Start **ff-wp-05-5uf.30** after the matched quote and single
  measurement work. Check all 730 rows under B3.
- [x] Price each matched path once using the existing cash engine.
  Bind checks to the verified opening volumes, including prior ties.
- [x] Compute the joint signal distribution on each possible stand.
  Pool only observed outcomes. Retain shared uncertainty across tests.
- [x] Enumerate no test, each test, both tests and each of four
  follow-up rules. Charge fees only for measurements actually taken.
- [x] Check the worst reachable spend against the budget. Use exact
  expected net gain for selection and show equivalent policies.
- [x] Return the chosen prescription, conditional mean and outcome
  probability at every leaf. Expose all costs and the information ceiling.
- [x] Preserve fixed, range and single-check modes. Add CLI help,
  parsing, error handling, tests and a reproducible stocked example.
- [x] Test P1–P3 finite values, redundancy, perfect and random signals,
  unreachable results, tiny differences, costs and invalid inputs.
- [x] Recalculate from the executable, compare with legacy output, check
  store files, run lint, tests and static checks. Close with evidence.
- [x] On `35d3ca3`, jobs `30152259505490837` and `30152259505490828`
  passed strict Clippy, 723 market, 179 CLI and 462 gym tests, including
  all 1,360 prior test names and four additions. All 17 repeats passed.
  Static checks passed 21/21. Both jobs acknowledged and released.
- [x] Recompute all eight policies for nine decisions. Match the single
  check and fixed reports, all 3,650 quotes across ten ranges and all
  nine malformed input refusals. Confirm unchanged store hashes.
  At $17, screen then confirm positives for $34.47 per acre net. At
  $16.99, buy confirmation alone for $31.86. See the
  [worked example](../README.md#when-should-i-buy-a-second-volume-check)
  and [retained proof](../docs/delivery/artifacts/8bc8d78caab92e228c463316a5aaab4b832a52bc953f1ca29dfecdcf34487551).
- [x] Close .30. All 130 artifact hashes and 731 B3 rows checked.
  No independent verifier, calibrated field, M2 or BD-887 claim.

## At what price does a cruise-based decision change? 2026-12-14

- [x] Recheck the graph at `1aa8be2`, the owner-set build host and
  dsr registration. No ready work or cycles. Keep BD-021 open.
- [x] Start **ff-wp-05-5uf.29** after .23 and .28. Check the parent,
  dependencies and acceptance, B3 and all 728 original rows.
- [x] Keep the fixed comparison and validate the world, evidence cut,
  draw roster, column pairing, stock, schedules and conditional weights.
- [x] Reprice only the selected product on sale, closing or both.
  Settle each physical path before weighting. Share calculations only
  for identical dated activities and closing quantities.
- [x] Compare exact weighted sums. Bound the search with monotone arm
  values, preserve ties and reversals, and refuse unfinished searches.
- [x] Report inclusive ranges, mean advantage and win, tie and loss
  probabilities at both ends. Preserve the original fixed result.
- [x] Extend the forest_stand argument parser and usage. Reject mixed
  flags and malformed inputs. Keep the volume check unchanged.
- [x] Require identical opening volumes in every comparison. Recompute
  the column, closing stand metadata and terminal tree list digests.
  Add tests for stale cash, a changed opening and substituted trees.
- [x] Verify 21 static checks and strict Clippy on `46a48e6`.
  Repeat both with these added checks before closure.
- [x] Test pointwise agreement, reversed arms, ties, sub-cent choices,
  mismatched projections, malformed schedules and search bounds.
- [x] Run all five focused tests, strict Clippy and 21 structural checks
  on `c56630d`. The static job verified 3,738 tracked files against
  the matching 729-row export and found all 1,145 scanned inputs.
- [x] Check the first revision's 1,359 package tests, 10 ranges and
  two legacy stdout hashes. Use the revised result for closure.
- [x] Exercise the compiled example against separate arithmetic on a
  stocked Sim cruise. Check store and base output stability.
- [x] Document the runnable comparison, assumptions and limitations.
- [x] Verify affected package tests, strict lint, formatting and
  structural checks. Retain evidence and close only on success.
- [x] Verify the closed tracker under B3, all 129 artifact digests,
  both local source refs and the original 728 rows. Keep the full
  gate and owner-dependent beads outstanding.
- [x] RCH jobs `30152259505490792` and `30152259505490793` on
  `c56630d` returned zero with ACK and release. All 1,360 tests
  passed (720 market, 178 CLI, 462 gym). The five focused tests
  and 22 repeat tests are outside that total.
- [x] Verify all 3,650 quotes across 10 ranges, six input refusals,
  both previous fixed-price stdout hashes and unchanged stores.
  The two observations moved the first winning sawlog offer from
  $64.46 to $65.90 per CCF. Check the README against both runs.
- [x] Close with the [replay and results](../docs/delivery/artifacts/d4a8889c8a1bc61dd1a7655bbc427aff5523da8e3930fcaf05305a1638e27881).
  Solo Sim verification only. Zero ready tasks or cycles. Of 597
  remaining tasks, 592 depend on BD-021. The Week-1, M1 and R6
  decisions remain open.

## Who keeps a freight saving? 2026-12-14

- [x] Recheck `014699c`, zero ready work, zero cycles, the missing
  build host and dsr registration. Start **ff-wp-07-i05.9** after .8.
- [x] Verify the parent, dependency and acceptance under B3. Preserve
  the original 727 rows and the plan table.
- [x] Match contract cash across several deliveries in the market
  kernel. Reject reused bills, payments and wood, missed contracts,
  changed measurements, wrong worlds, dates and money coordinates.
- [x] Prove input order independence, actual payments versus principal,
  single-cost accounting and failure on mismatches in market tests.
- [x] Parse the lower freight rate, owner implementation cost, fixed
  standing total, cut price and independent stumpage payment day.
- [x] Invoice closing once. Scale the actual cut net of waste once.
  Keep both stumpage agreements fixed as freight changes.
- [x] Reassess the original roads. Hold every assignment, original
  delivery, buyer and payment date constant in each closure scenario.
- [x] Reprice actual deliveries. Reconcile savings to tonnes and km.
  Report the owner and buyer shares, nominal cash, open balances,
  costs and the discounted effect of actual payments separately.
- [x] Verify no load, partial and split sales, late and absent cash,
  zero margin, alternate routes, malformed terms and input binding.
- [x] Check the compiled example with separate arithmetic. Compare
  previous output bytes. Document the runnable case and its limits.
- [x] Verify affected packages, strict lint, formatting and static
  checks. Retain the command evidence, close only on success and
  verify the final tracker, checks, hashes and local mirrors.
- [x] Job `30152259505490760` checked `98c2876` against the matching
  728-row export. All 21 static checks passed.
- [x] Strict Clippy for all targets of the three affected packages and
  all three focused portfolio tests passed on the same source.
- [x] All four focused CLI tests passed, including the $320 saving
  received on day 730 against a $300 immediate outlay. At 10% the
  nominal gain of $20 becomes a present loss of $35.53 to $35.54.
- [x] Job `30152259505490764` passed all 177 CLI, 462 gym and 716
  market tests. Match all 1,348 prior test names plus seven additions,
  excluding focused and repeat runs. All nine changed Rust files
  passed rustfmt. No changes to the planning table.
- [x] Verify the three contracts across 39 cases in 13 runs, including
  a bid permutation. Confirm 11 invalid capture requests exit 2.
  Match all 24 previous clearing and 17 competing mill output hashes.
- [x] Close **ff-wp-07-i05.9** with [commands and results](../docs/delivery/artifacts/7eb296940b21dcb679a012bf109bcf52e0a71c065f8158890607e26f2b89e7cc).
  Recheck 728 rows, 110 closed, 128 artifacts with matching hashes,
  no cycles and no ready tasks. All 727 original rows match `014699c`.
  BD-021, capture access, M1 and R6 retain their prerequisites.

## Where can this cut go if a mill closes? 2026-12-14

- [x] Recheck `b70e154`, zero ready tasks, no cycles and the missing
  registered build host. Start **ff-wp-07-i05.8** after .7. Verify
  the description, parent, dependency and 727 tracker rows under B3.
- [x] Draw only actual commercial lots from the harvest receipt. Keep
  origin, dates, product, landing, evidence and measurement basis.
- [x] Parse one to five named bids with volume, distance and payment day.
  Reject duplicate names, malformed terms and dates outside the episode.
- [x] Compile one dated road network. Assess haul per tonne. Share the
  whole-trip fleet across outlets. Apply closures through the allocator.
- [x] Split original lots across assignments. Bind each acceptance to
  the route and buyer, retain the remainder and settle the actual invoice.
- [x] Reconcile cut, shipped and stranded tonnes, netback, per-buyer
  cash and open balances. Check guarded value and null comparisons.
- [x] Replay one missing mill at a time from the identical opening.
  Show the effect of losing a preferred buyer and of losing headroom.
- [x] Exercise ties, permutations, split lots, original mode parity,
  delayed and missing payments, fleet cliffs, zero and negative margins.
- [x] Run the compiled example against separate calculations and
  document a reproducible example including scope limits.
- [x] Job `30152259505489713` on `0c3ea79` passed all 173 CLI,
  462 gym and 713 market tests. Match all 1,341 prior test names
  and confirm the seven additions. Exclude focused and repeat runs.
- [x] Compare 17 executable runs with separate calculations across
  55 cases. Confirm the tie at $9,600 flips on dates alone. Match
  24 prior clearing runs byte for byte. Verify 9 invalid mill inputs
  and 8 invalid clearing inputs exit 2 without writing results.
- [x] Run formatting, all affected tests, strict Clippy and static checks.
  Investigate failures, compare prior outputs, retain command evidence
  and recheck the closure, hash set and dependency graph.
- [x] Strict Clippy passed on `0c3ea79` for all targets of the CLI,
  gym and market. The initial static run had no admission, then
  `30152259505489705` exited 120 before executing checks. RCH
  confirmed release of the failed job. Job `30152259505489728`
  passed 21/21 checks including all 108 prior close reasons.
- [x] Format the new test in `harvest_custody.rs`. Confirm identical
  rustfmt output to the tested source, with all surrounding code
  byte-identical to `b70e154`. Verify formatting of the other seven files.
- [x] Recheck `edae083` after formatting. RCH turned down the
  first reservation before execution. All 17 custody tests passed
  on the replacement worker in job `30152259505489757`, followed
  by all 21 static checks.
- [x] Close **ff-wp-07-i05.8** with [commands and results](../docs/delivery/artifacts/df73b5cd7a71db9a6e0d93f52998f8995ba5d2117401812df8839db7086090ba).
  Recheck 727 rows under B3, 109 closed, 127 artifacts with matching
  hashes and no cycles. The 726 earlier rows remain byte-identical.
  No ready work. BD-021 still requires a registered build host and
  dsr. Week-1 access, M1 activation and R6 owner decisions remain open.

## Clear the cut against mill demand and fleet capacity, 2026-12-14

- [x] Recheck `fb624f6`, zero ready, no cycles, one registered local host
  and the remaining capture, milestone and publication dependencies.
- [x] Start **ff-wp-07-i05.7** after .3 and .4. Record acceptance,
  explain the standalone example and verify all 725 B3 rows.
- [x] Add an exact physical limit to the single-market scan. Preserve
  curve slopes, support, units, first crossing, work bound and original API.
- [x] Test a cap between unequal knots, zero capacity, ties exactly at
  the cut, nonbinding limits, invalid quantities and unchanged results.
- [x] Build supply from commercial sawlogs after the policy, demand
  from the mill offer and transport from the existing whole-trip shift.
- [x] Show exact quantities and price bands. Export once at thousandths
  of a tonne and cents per tonne with half-even rounding.
- [x] Split and retain measured lots. Match each original payment slot
  to the accepted part. Conserve mass at the landing and after delivery.
- [x] Account for zero sales, unpaid invoices and unsold wood. Keep
  incomplete comparisons unranked. Replay both band endpoints separately.
- [x] Exercise CLI parsing, crossed schedules, zero, marginal and full
  loads, partial lots, invoices, late payments and treatment reversals.
- [x] Reconcile compiled output with independent calculations and the
  existing fleet and schedule modes. Check the original guarded tests.
- [x] At `5300737`, job `30152259505489344` passed 21/21 checks.
  Job `30152259505489339` passed 24 executable runs, eight invalid
  offers and all 44 repeat tests. Job `30152259505489335` passed
  167 CLI, 461 gym and 712 market tests, then exited 101 at strict
  Clippy. Four large error results and three nested conditions came
  from unchanged gym code.
- [x] Share immutable harvest assessments on successful and failed
  steps, keep the same public error fields, preserve every guard
  evaluation and retain the first refusal. Add a refusal lifetime test.
- [x] At `9e789df` all 21 static checks passed. The three nested
  conditions passed Clippy. Guarded errors fell from 424 to 128
  bytes, still at the lint threshold on four functions.
- [x] Box only the failed step inside `GuardedStepError`. Document the
  field type change. Recover the original step by value and recheck
  both unapplied actions before dropping it in the lifetime test.
- [x] Recheck `7d231da` with all 21 static checks. Strict Clippy now
  reached the annual commerce tests. Remove two redundant copies
  and simplify the cash observation lookup. Keep all assertions.
- [x] Verify all 14 changed Rust files with rustfmt. At `428c8cb`
  RCH `30152259505489515` passed strict all-target Clippy and the
  full CLI, market and gym suites. Repeat on `5ea80c8` after the
  registry repair. Exclude the interrupted run on hz3.
- [x] On `5ea80c8`, job `30152259505489597` passed strict Clippy,
  167 CLI, 712 market and 462 gym tests. No skips. Match the original
  test names and the new lifetime test. Count neither the seven
  focused tests nor the 44 repeats twice.
- [x] Match all 24 executable report hashes across five revisions.
  Reconcile quantities, invoices and present values independently.
  Check one replay and eight invalid calls. Document the
  [worked example](../README.md#how-much-of-the-cut-will-the-mill-buy).
  Close **ff-wp-07-i05.7** with [commands and results](../docs/delivery/artifacts/d87d3181a9eaa8ba6b5c8ceabd65741c46471acaec6498e9b51c2793a413e57f).
  Single supplied mill only. No calibration, real orders, network
  clearing, independent review or sealed confirmation.

## Restore the command registry round trip, 2026-12-14

- [x] Start **ff-wp-00-a5b.6** for the single failure among 1,156
  xtask library tests on `7d231da`. Retain both sides of the byte
  comparison from RCH `30152259505489504`.
- [x] Find the sole difference in the five inventory assimilation
  caveats. Match the existing writer, preserve all 71 parsed rows,
  including 13 refusals on this command, and keep the 57 dispatched
  commands and the generated table unchanged.
- [x] On `5ea80c8`, job `30152259505489533` passed all 21 static
  checks and all 1,156 xtask library tests, including 39 CI tests.
  Verify the round trip was the only changed result. Pass all ten
  inventory tests and 24 focused registry and refusal tests across
  core, claim and ledger. Close **ff-wp-00-a5b.6** with the
  [comparison and rerun](../docs/delivery/artifacts/d062f3c21ed62248eca9054809296ff88e96195c145abc160e7811ad68a72edc).
- [x] Read both close reasons back. Check all 126 artifact hashes and
  all 726 rows under B3. Preserve the 724 original rows byte for byte.
  Zero cycles or ready tasks. Of 618 unfinished issues, 21 are epics.
  The remaining 597 tasks reach BD-021 (592), BD-115 (479), BD-444
  (246) or the R6 publication decision (2). Counts overlap. No host
  was registered, source admitted or milestone advanced.

## Is an opening volume check worth its cost? 2026-12-14

- [x] Recheck `aca9f10`, zero ready tasks, the missing build host and
  the all-outside growth result. Start **ff-wp-05-5uf.28** after .27.
  Record the acceptance criteria and verify all 724 rows under B3.
- [x] At `e7ba9dc`, add a stocked Sim opening with 100 or 120 trees
  per acre. Keep the sparse prior, original clock and growth limits.
- [x] Evaluate an explicit threshold against the first opening on each
  pair. Refuse invalid tests, missing witnesses and different openings.
- [x] Compute expected losses for choosing either action, the perfect
  information ceiling and exact decisions after each observed result.
- [x] Charge a single fee. Determine the net sign before rounding.
  Distinguish zero probability from a tie and tiny positive probability.
- [x] Expose the calculation through `--check-volume`. Require the
  product, threshold, sensitivity, specificity and fee.
- [x] Check all seven Rust files with rustfmt. After worker disk
  refusals, job `30152259505489146` verified the archive, all 1,137
  scanned inputs and 21/21 static checks, including 105/105 closures.
- [x] Reproduce the arithmetic limit on `30152259505489139`.
  CLI 162/162, market 708/709 and growth 25/25. The new unequal
  weight market case and the standalone single-cruise check exhausted
  the 16,777,216 work units. The paired case passed eight comparisons.
- [x] At `e439ba4`, share exact half-even rounding of posterior
  means, probabilities and measurement values. Use a signed quotient
  and remainder directly. Keep the work limit and failing inputs.
- [x] Verify 102 scaled signed cases against the core rounding rule
  and check both invalid denominators. Require the eight original
  successful reports to remain byte-identical.
- [x] Check validity on both decisions and both stocking scenarios.
  Compare ordinary reports to the prior bytes and test quote refusals.
- [x] Test perfect, coarse, noisy, inverted and uninformative checks,
  unreachable outcomes, exact ties, rounding, reversals and bad inputs.
- [x] Compare physical openings and discounted results against separate
  calculations after restart. Check store hashes on reads and refusals.
- [x] At `e439ba4`, all eight changed Rust files pass rustfmt and
  job `30152259505489182` passed 21/21 static checks. On `ts1`,
  `30152259505489189` passed 710/710 market, 25/25 growth, strict
  Clippy, all nine measurement checks and all four ordinary reports.
  CLI 143/162. All 19 failures reported REF-245. The separate Cargo
  build directory was under `/data/build/cargo` on ZFS. The examples
  running against the ext4 source volume passed.
- [x] Set both Cargo directories to the ext4 checkout for this run.
  On the same worker and code, `30152259505489214` passed 162/162 CLI,
  710/710 market, 25/25 growth assimilation and strict Clippy. All
  21 focused repeats passed. All 13 reports matched byte for byte.
- [x] Document the [worked example](../README.md#what-is-a-volume-check-worth-before-harvest)
  and storage settings. The assumed check adds $32.43 per acre before
  the fee, $22.43 after it. No field calibration or delay modeled.
- [x] Verify job completion and release. Close .28 with the retained
  [commands and outputs](../docs/delivery/artifacts/876ceb44eb75014bc77a8ff4e0eabf0b990804e3c2225e07bcefa1632022b3a8).
  Check all 124 artifact hashes and 724 B3 rows. All 723 previous
  rows are unchanged. There are 106 closed, zero ready and no cycles.
  The 597 remaining tasks and 21 epics still depend on the CI hosts,
  federal capture, M1 activation or R6 publication decisions.

## Discounted Sim prescriptions from retained cruises, 2026-12-14

- [x] Check main at `23cd031`, zero ready issues and the four existing
  prerequisites. Start **ff-wp-05-5uf.27** after .25 and .26. Verify
  all 723 issues with the B3 check.
- [x] Reuse one retained stand, evidence cut, belief, roster, calendar,
  member, rates and response cards for both physical projections.
- [x] Match all 64 draws and eight conditional particles by identity.
  Reject different openings, unordered lists, bad mass and missing paths.
- [x] Price each positive pair through the existing dated cash, residual
  stock and discount code. Keep removals separate from standing inventory.
- [x] Compute each signed difference before the mean and quantiles.
  Report the mass of A wins, ties and B wins under the cruise assumptions.
- [x] Supply a runnable early harvest and deferred harvest example.
  Preserve the existing physical and opening reports.
- [x] At `5db681f`, verify the archive, tracker and all 1,136 scanned
  inputs on job `30152259505488880`. All 21 checks passed, including
  104 existing close reasons. The first market attempt hit worker
  disk limits before compilation. Its retry timed out in the queue.
- [x] Review money encoding. Preserve numeric opening percentiles and
  encode every discounted amount as a signed decimal string. Compare
  both saved and fresh reports through the canonical reader. Require
  the example to retain its out-of-range growth warning.
- [x] Trace the initial failures. At `5db681f`, job `30152259505488886`
  passed 159/161 CLI, 702/705 market and 25/25 growth tests. The
  wrong cents representation broke three market cases and one opening
  report. The new example also refused the unaligned cruise cut.
- [x] Verify `ec296d0` on `30152259505488923`. The twenty focused
  repeats passed. Full CLI 160/161, market 705/705, growth 25/25,
  strict Clippy passed. Standalone comparison and the new CLI example
  still refused a cut one second past January 1 with REF-218. Static
  checks 21/21 on `30152259505488903`.
- [x] At `095733c`, keep the recorded instant, take a separate cut
  at the first eligible January boundary and supply the corresponding
  cohort and opening metadata. Require January 1, 2027 in the example
  test for an append one second after January 1, 2026.
- [x] At `095733c`, rerun 7 CLI process cases, 6 opening inventory
  cases and 7 regime cases. Check ordering, reversal, ties, refusal,
  incomplete support and half-even rounding. All 20 passed.
- [x] Reopen two stores and run the unpriced CLI for both regimes.
  Independently recompute sale proceeds, carry and residuals on 512
  matched pairs per store, then check the differences, probabilities
  and percentiles. Reverse both decisions. Check matching output on
  restart and all 23 and 26 file hashes after successes and refusals.
- [x] Repeat both opening valuations and force resampling on all
  64 draws. Preserve the growth warning. Publish the two-year example
  means of +3.10 and −4.40 USD/ac with the supplied assumptions.
- [x] Review both contracts and the unchanged test expectations. Check
  all 12 changed Rust files with rustfmt. On `30152259505488992` all
  1,136 scanned inputs were available and 21/21 static checks passed.
- [x] On `30152259505488972`, CLI 161/161, market 705/705, growth
  assimilation 25/25. All 891 passed, none skipped. The 20 focused
  repeats are excluded. Strict Clippy passed for all CLI and market
  targets. Both successful jobs acknowledged completion and released
  the sources, worker slots and trees.
- [x] Close **ff-wp-05-5uf.27** with the [commands, sample results and
  independent calculations](../docs/delivery/artifacts/3dfe32d70f4479a447043e7e030f320b055556241051bc898d3e4d9adfbe467a).
  Recheck 123 artifact digests, all 723 tracker rows and zero cycles.
  The previous 722 records are byte-identical to `23cd031`. There are
  105 closed issues, 597 unfinished tasks, 21 unfinished epics and
  zero ready. The four prerequisites are still two-host CI, authorized
  source capture, M1 activation and the R6 publication decision.

## Successive Sim cruises and standing value, 2026-12-13

- [x] Check main at `03c7a0e`, the active blockers and the empty ready
  queue. Start **ff-wp-05-5uf.25** and **ff-wp-05-5uf.26** with their
  retained-cruise, landbase and opening-value prerequisites. Verify
  all 722 issues and 720 untouched original records.
- [x] Select one record or an ordered sequence. Check membership,
  journal order, active status, design and tally bytes at one cut.
- [x] Freeze the prior once. Pass the previous posterior and canonical
  observation digests to each later update. Preserve the single read.
- [x] Show the evidence path, effective sample sizes and resampling.
  Exercise opposite observations, a later correction, duplicate
  content, changed order, missing data and historical replay.
- [x] Share product settlement with opening value. Test whole-list
  prices, conditional mass, equal-weight draws and monetary rounding.
- [x] Add a read-only value example. Require a named Sim stand and
  coverage of every positive-mass product. Preserve existing refusals.
- [x] Compare single and paired estimates to independent calculations.
  Check the executable after restart, unchanged files, unsupported
  prices, invalid weights, arithmetic limits and missing observations.
- [x] At `199866e`, rerun the four process tests and six market cases.
  Compare both fresh executables to separate arithmetic. All eight
  money statistics match. Identical output after restart, all 15 and
  18 store file hashes unchanged. The single-cruise report matches
  the prior retained SHA-256. Force all 64 draws to resample on step
  one and replay both updates. Document the observed results.
- [x] Check formatting for the ten Rust files. Verify the committed
  tracker and all 1,130 scanned inputs. RCH `30152259505488281`
  refused disk admission. The same inputs on `30152259505488347`
  passed 21/21 static checks and 102/102 existing close reasons.
- [x] Diagnose the new paired example assertion in `30152259505488286`.
  The saved report had sorted fields and integer ESS 8. The in-memory
  value held 8.0 and insertion order. Compare both through the same
  canonical codec. Keep the price assertions and also check belief,
  posterior history, calibration, validity and the entire volume row.
- [x] Rerun the example and suites at `e133c7f`. The initial
  request returned 103 before admission. On ts1 job
  `30152259505488432` all seven example tests passed. The standalone
  prices and volumes reproduced. The CLI suite passed 138/154.
  All 16 failures were unsupported test storage (REF-245), including
  the four focused cases. Market passed 692/692, growth 25/25.
  The worker still refuses unsupported storage. Static job
  `30152259505488382` passed all 21 checks.
- [x] Inspect the strict Clippy failure at `regime/rows.rs:250` on
  `199866e`. Collapse the pre-existing nested check, preserving
  short-circuiting, tie handling and the comparison budget.
- [x] Include the three normally ignored synthetic regime cases in
  the repeat run as tests only, without creating gate records.
- [x] Merge concurrent `6db706e` preserving all six new menu tests.
  Verify the sole remaining diff in the search file is the equivalent
  short-circuit condition. Check all 12 changed Rust files for format.
- [x] Verify `18fc801` on compatible storage. Job `30152259505488442`
  passed all 154 CLI, 698 market and 25 growth assimilation tests,
  including the nine harvest row tests and all 16 earlier storage
  refusals. No skips. The four CLI and six market focused repeats
  are excluded from the total. Strict Clippy passed for both
  packages and all targets. Confirm exit 0, ACK, source and pair
  release and tree retirement.
- [x] After disk refusals on jobs ending 8453 and 8456, verify
  `18fc801` with `30152259505488491`. All 21 static checks passed.
  Recovered exit 0, ACK and resource release.
- [x] Close both Beads against the [retained commands, sample reports,
  oracle and results](../docs/delivery/artifacts/daffa1a84fae9f46e6742b6ba03713dbd9a1b634328441e71993c2dda00fec22).
  B3 validated 722 issues. All 720 earlier rows are unchanged, 104
  issues closed, 618 unfinished, zero ready and zero cycles. All
  122 proof files match their BLAKE3 names. Each of the 597 unfinished
  non-epics still needs BD-021, BD-115, BD-444 or the R6 decision.
- [x] Fast-forward both local mirrors to the concurrent class compilation
  change `dc85206` before recording this evidence. It leaves the
  posterior module, examples, cruise tests and market code unchanged.
  The results above are for `18fc801`.

## Sim stand uncertainty and linked forecast follow-through, 2026-12-13

- [x] At `6a0426b`, reconcile zero ready tasks against active blockers.
  Resume **ff-wp-08-w8c.14**. Trace §14.7 from the command to the
  single-list opening and compare it with `574502e`. Start **ff-wp-05-5uf.24**.
- [x] Recover the pinned run at `6a0426b`. Job `30152259505487895`
  passed 389 ledger and 148 CLI tests in 32 targets, with only
  `labruntime::protocol_seeds_0_999` filtered. All six link cases
  passed, including the five earlier failures. Verified exit, ACK,
  source and pair release and tree retirement.
- [x] Run the ledger doctests and both forecast process scripts.
  Check all 11 witness steps and 67 forecast steps, including lane
  selection, stable heads and reopening. All 9 doctests and 78 steps
  passed on `0110619`. Job `30152259505488003` also passed strict
  Clippy on every CLI target. Confirmed terminal exit and releases.
- [x] Bind a Sim stand to one verified journal record and its retained
  tally. Check world, cut, footprint, design, coverage and supersession.
- [x] Parse an explicit assumed observation law and exactly 64 ordered
  draws with eight tree lists each. Bind the prior and seed independently
  of the observed tally. Keep model and journal identities distinct.
- [x] Call growth assimilation and market stock measurement. Show means,
  5th/50th/95th percentiles, product bands, ESS and resampling counts.
- [x] Preserve quantity selection and existing openings. Refuse ambiguous
  sources, unsupported joint aggregation and single-list projections.
- [x] Write the shared 12-inch example and process tests. Document the
  two kinds of cut and the storage requirement. Confirm B3 across 720
  issues and zero active cycles. Source committed in `0110619`.
- [x] Check all seven edited Rust files with rustfmt. Calculate the
  12-inch case independently before comparing executable results.
  The expected sawlog mean is 618.507718 ft³/ac. The expected total
  drops from 1046.516985 to 1042.756667 with the smaller observation.
- [x] Exercise retained evidence and changed observations in new processes.
  Check replay bytes, read-only failures, bad rosters, missing models,
  stale records and numerical answers. Run the example with the real
  executable in a disposable Sim store and compare the README table.
- [x] Reproduce the missing landbase dependency on `0110619` (20/21).
  Add the actual FMT-LB-1 producer in `39bb669`. Job `30152259505488024`
  matched all 3,713 tracked files and passed 21/21 remotely. RCH
  returned 102 during Linux-to-Mac binary retrieval after remote
  exit 0. Confirmed the transfer refusal and resource release.
- [x] After forecast closure, correct the missing FMT-VERBS-1
  declaration. Job `30152259505488121` passed all 21 checks on
  `d607570`, including 101/101 close reasons. Verified release.
- [x] On `0110619`, job `30152259505488118` passed 151 CLI tests
  and three market tests. Both new process tests passed again in
  isolation. The 12-inch case matched all nine calculated quantities.
  No file changed on read. All 64 draws resampled under the concentrated
  prior. Restoring the original prior reproduced the original bytes.
- [x] Recover both inventory jobs. The duplicate trj compile was
  stopped before tests after the other worker finished. No credit for
  that run. Close **ff-wp-05-5uf.24** with the
  [stand output and commands](../docs/delivery/artifacts/0437461094c91a8a2f32e2e69a13c64a3b75eb36935826355f50b013ff5f9374).
- [x] Verify the export with both closures. All 121 evidence hashes
  matched. B3 found no problems in 720 issues. No active cycles or
  ready tasks. The other 718 original issues are byte-identical.
- [x] Keep BD-021, BD-115 and BD-444 in progress and R6 blocked.
  They require registered CI hosts, real capture access and terms,
  milestone activation and an owner decision on the dated pins,
  respectively. No gate or field evidence claimed here.

## Linked forecast registrations on 2026-12-13

- [x] Reread the eligibility, registration and command paths at
  `fa52449`. Confirm zero ready work and zero cycles. Start
  **ff-wp-08-w8c.14** and check B3.
- [x] Reproduce the failures on `fa52449` with only the new tests.
  Job `30151538806621784` reproduced five failures. The repeated
  baseline in the original order passed. Recovery confirmed exit 101.
- [x] Follow links from either end, preserving the first input cut,
  last covering sequence and original bootstrap receipt.
- [x] Preserve reply order. Move a reused baseline ahead of its
  candidate on disk only when the reference would be ambiguous.
  Document how earlier records without batch IDs are read.
- [x] Use one captured prefix for eligibility in view, ledger and due
  on `a67aa67`. Reuse linked verdicts within each command.
- [x] Check the five edited Rust files for formatting in changed
  lines and both command scripts with `bash -n`. Strict Clippy for
  both packages passed in job `30151538806621782` with 147 hashes
  verified against the commit.
- [x] Run the three bootstrap input tests and eleven frozen chain
  steps locally. Run the 21 static checks before closure on RCH.
  Job `30151538806621802` verified all 100 prior close reasons with
  all 1,120 static inputs present. The nine changed files, tracker
  copy, runner and history bundle matched the transfer receipt.
- [x] Check the complete Week-1 capture path with loopback fixtures.
  A partial export missed files and the 10/s test exceeded 0.9 s
  under load. The complete `a67aa67` export passed all 90 tests and
  13 capture steps with the same assertions. No live publisher run.
- [x] Fast-forward the local branches through `fa4a41c` to preserve
  concurrent growth, market, gym and CLI work. Keep the forecast
  comparison pinned to `a67aa67`.
- [x] Retain [partial evidence](../docs/delivery/artifacts/4ec5b10cf9cb7ed42417f9493f664cb60504d347ada8f925206f1a5f90962532).
  Verify 119 hashes and 718 unchanged prior issues. B3 found no
  problems in 719 issues. There are no ready tasks or cycles.
  The other 597 unfinished non-epics trace to BD-021, BD-115,
  BD-444 or the owner's R6 decision.
- [x] Reconcile package jobs `30151538806621800`, `30151538806621839`,
  `30151538806621883` and `30151538806622100`. All four received
  RCH-E330 before Cargo started and released their sources. Further
  attempts encountered a busy worker or registry lock.
- [x] Exercise the repaired readers after reopening and on retries.
  Check lane filtering, separate pairs, repeated IDs, changed order
  with and without an intervening witness, and unchanged heads.
- [x] Complete the package suites, documentation tests and the
  11 witness and 67 CLI checks. Verify terminal results and releases.
- [x] Close **ff-wp-08-w8c.14** with the
  [passing comparison](../docs/delivery/artifacts/02c0813b4b23d5a0c9b037e6a28b9ca90152a43b7c78fcfcad08903132aa81c1).
  The seed stress test was outside this run. No live witness or gate credit.

## Forecast eligibility on 2026-12-13

- [x] Read the changes since `65066f8` and follow backfills into the
  eligibility readers. Confirm zero ready tasks. Start **ff-wp-08-w8c.13**.
- [x] Run just the test module over `7b70593`. Job `30151538806621415`
  reproduced all five failures. Three decisions missed 225, loss of
  publisher bytes missed 218 and the corrected receipt failed to qualify.
  Same-job recovery confirmed exit 101. The worker released the sources.
- [x] Import identical publisher bytes under a second source. Prove
  membership before registration, resolve and require 225 for using
  the study outcome as an input. Check both ledger rows.
- [x] In `0b643f6`, bound every connected registration by its strict
  target start where applicable and by the earliest known publication.
  Preserve stricter caller bounds, boot receipts and pending reports.
- [x] Use actual manifest members and distinct input and target periods
  in the witness probe. Check the forecast head around each read.
- [x] Verify strict Clippy on both packages at `0b643f6`. Job
  `30151538806621366` passed with 147 matching hashes. All ten M0
  inventory checks passed. Fill in the Beads acceptance field and
  confirm zero B3 problems across 718 issues.
- [x] Run the Python handoff checks. All three loopback bootstrap tests
  and all 11 frozen-chain steps passed with isolated output.
- [x] Review all six Rust files and the shell probe. Wrap the call to
  `evaluate_batch` in `verbs.rs`. Check that rustfmt would change
  none of the edited lines and that the script passes `bash -n`.
- [x] Check all nine compile-fail examples. Job `30151538806621423`
  passed and 147 hashes matched the tested revision.
- [x] At `f9276b8`, job `30151538806621429` passed all 93 forecast
  registry tests including the five failures above. Recovery confirmed
  exit 0. Job `30151538806621448` passed 21 static checks and verified
  all 99 existing closures before the new close.
- [x] Exercise the witness probe and the CLI in fresh stores. All 11
  witness outcomes and 67 CLI steps passed at `f9276b8` in job
  `30151538806621586`. The eight 225 reasons matched. All 26
  non-writing refusals preserved both heads. The 270 conflict appended
  one claim and one forecast revision. Recovery confirmed exit 0.
- [x] Investigate job `30151538806621368` on `trj`. It passed 396 tests
  and failed 135 with 135 storage refusals (245). Recovery confirmed
  exit 101. The waiting probe job `30151538806621403` stopped before
  execution. Both released their sources.
- [x] Repeat both package suites on `vmi1149989` at `f9276b8`.
  Job `30151538806621620` passed 531 tests across 32 targets. Both
  runs excluded only `labruntime::protocol_seeds_0_999`. Same-job
  recovery confirmed exit 0. Generated files prevented per-file
  receipts on the suites and process checks.
- [x] Close **ff-wp-08-w8c.13** on
  [retained evidence](../docs/delivery/artifacts/def29f7fed4b6ff2fe7093f289b76cc69e691e0d03e0279ab56ef7fe996debba).
  Verify 118 BLAKE3 hashes and 717 unchanged issue rows. B3 reported
  no problems across 718 issues. There are 100 closed, 614 open, three
  in progress and one blocked, with zero ready issues or cycles. The
  597 unfinished non-epics still depend on BD-021, BD-115, BD-444
  or the owner's R6 decision.
- [x] On `b8e05c6`, job `30151538806621717` passed all 21 static
  checks and 100 close reasons. All 1,120 inspected inputs were present.
  The 12 changed paths, runner, history bundle and tracker copy matched
  the source receipt. RCH confirmed exit 0 and release. Both local and
  origin branch pairs pointed at the closure when checked.

## Forecast backfills on 2026-12-13

- [x] Read the settlement changes at `65066f8` from preview through both
  journals. Check ready tasks and mark **ff-wp-08-w8c.12** in progress.
- [x] Reproduce four failures on `65066f8` with just the tests overlaid.
  Job `30151538806621223` passed 11 of 15. The preview changed snapshots,
  duplicate bytes advanced sequence 7 to 8, two revisions got number 1
  and the new in-horizon value failed to return 270.
- [x] Separate the original scoring choice from newly imported evidence.
  Keep registration and eligibility tied to actual publication times.
- [x] At `0962b00` verify refusal 218 for missing original bytes, restart,
  stable revision numbers and both journals. All 15 resolution tests passed
  within 524 tests across the two packages in job `30151538806621225`.
  Strict Clippy passed in `30151538806621226` with 147 matching file hashes.
- [x] At `e4d87a7` check a void revision remains visible on retry. Remove
  the revision publisher file and claim in turn, then restore and retry.
  Job `30151538806621247` passed 526 tests across 32 targets, including
  88 forecast registry tests and the CLI adapter. Both package runs excluded
  only `labruntime::protocol_seeds_0_999`. Same-job recovery confirmed
  both exits. Generated files prevented per-file receipts on these runs.
- [x] With just the final test module over `0962b00`, job
  `30151538806621243` failed two of five. It omitted the void revision
  and returned success without the publisher file. Recovery confirmed 101.
- [x] Run the real CLI and probe in job `30151538806621241`. All 67 steps
  passed. On 270 the claim sequence advanced 1 to 2 and the forecast
  sequence 52 to 53. The retry kept the original record and store digest.
  The other 26 expected refusals preserved both heads. Recovery confirmed
  exit 0. Generated scratch files prevented a per-file receipt.
- [x] Check all nine compile-fail examples, including a supplied outcome.
  Job `30151538806621239` passed with 147 matching source hashes.
- [x] Run the ten M0 inventory tests. Dispatch remains 57/59. Of 24
  planned gates, 12 have slots and six have exports. Verify the 315
  changed Rust lines against rustfmt and preserve the generated Beads table.
- [x] Check the product revision before closure. The first worker refused
  disk admission. Job `30151538806621265` passed all 21 static checks on
  ts1 with all 1,120 inputs, 98 close reasons and 14 matching file hashes.
- [x] Confirm strict Clippy on both packages at `e4d87a7`. Job
  `30151538806621238` passed with all 147 source hashes matching.
- [x] Close **ff-wp-08-w8c.12** with [both comparisons, commands and results](../docs/delivery/artifacts/304b4e8e73c1e42445bb5346a22e6431df2ab779fccd53678238b9912df081c1).
  Add the missing interface and dependency explanation. B3 found zero
  problems in 717 issues. All 716 previous entries remain byte-identical.
  All 117 artifact hashes match. No cycles, dirty issues or ready tasks.
  All 597 unfinished non-epics trace to BD-021, BD-115, BD-444 or the
  owner decision on R6. The other 21 unfinished issues are epics.
- [x] Recheck `8161be6` after closure. Job `30151538806621301` passed
  21/21 checks, including 99/99 close reasons. All 1,120 inputs were
  present and 15 file hashes matched. Local and remote main and master
  all pointed to this revision at verification. No milestone credit.

## Forecast resolution and restart on 2026-12-13

- [x] Review the forecast changes through `17f47fd`, trace their readers,
  check ready work and mark **ff-wp-08-w8c.11** in progress.
- [x] Exercise withdrawal twice. Compare the scored digest and both journals.
- [x] Score the final in-horizon revision. Check the due list, ledger and retry.
- [x] Confirm preview refuses a missing, ambiguous or redacted outcome.
  Check both heads. Verify an unobservable outcome remains void on retry.
- [x] Move committed resolution evidence aside. Check due, ledger, eligibility
  and resolution, then restore it and check recovery.
- [x] Resolve multiple revisions together. Check each claim's recorded
  sequence and the links from its resolution, including crash recovery.
- [x] Correct the unregistered source in the first test fixture. The second
  focused run passed all 80 registry tests and the CLI adapter test on ts1
  in job `30151538806620969`. Same-job recovery confirmed exit 0.
- [x] Run the same nine resolution tests on `17f47fd` with only the test
  module overlaid. Eight failed in job `30151538806620997`. The two void
  retries advanced heads 6 to 7 and 14 to 15. Two scored records stayed due.
- [x] Review the changes and test `d8a39ed` on ts1. All nine cases passed
  within 518 passing tests across 32 CLI and ledger targets. Same-job
  recovery confirmed exit 0 for `30151538806620978` and 101 for the
  comparison. The 1,000-seed protocol below was excluded on this revision.
- [x] Compare the observation checks in baseline selection and resolution.
  At `d8a39ed` job `30151538806621005` accepted a different method and a
  model-authored row. An invalid later revision reached 270. Three new
  tests failed and the Georgia example passed. Recovery confirmed exit 101.
- [x] Verify refusal 256 before either journal changes. Check a claim
  carrying an owner identity in place of a mirror. On `4519e83` all 12
  resolution cases passed within 83 registry tests. Across both packages
  job `30151538806621010` passed 521 tests in 32 targets with the same
  single exclusion. Same-job recovery confirmed exit 0.
- [x] Recheck M0 inventory. All 10 tests passed. Dispatch remains 57/59.
  Of 24 planned gates, 12 have slots and six have exports.
- [x] Run all 64 checks through the CLI and probe. Job `30151538806621047`
  passed on ts1, including 26 expected refusals. The six new checks cover
  preview, commit, stale confirmation, retry with a different clock, ledger
  and due. The store digest stayed fixed after commit. Recovery confirmed
  exit 0. Generated scratch data prevented per-file test receipts.
- [x] Run all nine ledger compile-fail examples. They passed in job
  `30151538806621058`, including the caller-supplied outcome case.
  The receipt matched 147 source files at `4519e83`.
- [x] Run strict Clippy on both packages and compare the received files.
  A deadline on trj and an incomplete disk monitor record on vmi1227854
  both ended with exit 137. After release, job `30151538806621194` passed
  on vmi1227854 with warnings denied and 147 matching source hashes.
- [x] Run the 18 required checks plus claims, partners and programs on
  `4519e83`. All 21 passed in job `30151538806621092`. All 1,120 inputs
  were present and all 97 existing close reasons passed. The receipt matched
  the 12 changed files, the runner, the tracker copy and the history bundle.
- [x] Close **ff-wp-08-w8c.11** with [the commands, failures and results](../docs/delivery/artifacts/cdee762b5f5cdc253327c39651d05ffdacca6204f8dd9753bc761fecf1681af0).
  All 116 delivery hashes verified. The 715 prior issues are byte-identical.
  B3 found zero problems in 716 issues. No cycles, dirty issues or ready tasks.
  Of 618 unfinished issues, 21 are epics. All 597 others reach BD-021,
  BD-115, BD-444 or the owner decision on `ff-wp-00-a5b.1`.
- [x] Verify the evidence and close reason on `e3d0eb2`. All 21 checks
  and 98/98 close reasons passed on ts1 in job `30151538806621205`.
  All 1,120 inputs were present. The receipt matched the 13 changed files,
  history bundle, tracker copy and runner. No live capture or milestone credit.

## Forecast input eligibility on 2026-12-13

- [x] Trace bootstrap SHA-256 lookup, duplicate imports and eligibility.
  Mark **ff-wp-08-w8c.10** in progress and check its prerequisites.
- [x] Reproduce a four-line import with duplicate input releases and a
  missing publisher object. Remove the input after import and check eligibility.
  At `8e8e769` the missing input advanced the head from 2 to 8, the duplicate
  admitted four forecasts and the later removal still returned `Eligible`.
- [x] Use the original registration sequence for retries. Verify each distinct
  referenced object. Preserve unknown, ambiguous and unrelated input handling.
  Check publication and fetch time against the first covering receipt.
- [x] Restore the input, check the journal, add a later duplicate, retry and
  check eligibility again. Confirm 225 on a publication after the receipt.
  A damaged unrelated input does not block the valid chain.
- [x] Verify `2d1273b`. Strict Clippy passed for CLI and ledger. The first
  combined run printed 512 passes before the worker monitor stopped it.
  The same command passed on rerun with 512 tests across 32 targets,
  including all 74 forecast registry tests and 148 CLI tests.
- [x] Run the excluded ledger crash protocol separately on `2d1273b`.
  All 1,000 seeds passed across seven crash points in 2,582.94 s.
  No partial outputs, lost checkpoints, leaked scopes or replay failures.
  The generated summary and scratch directories triggered an RCH transfer
  check. Recovery of the same ts1 job `30151538806620768` confirmed exit 0,
  terminal acknowledgement and resource release. No per-file receipt.

  ```sh
  cargo test -j 2 --locked --config profile.test.debug=0 --config profile.test.incremental=false \
    --config profile.test.package.fforest-ledger.opt-level=1 \
    --config profile.test.package.fforest-core.opt-level=1 \
    -p fforest-ledger --test labruntime_protocol -- labruntime::protocol_seeds_0_999 --exact --nocapture
  ```

## Forecast publication evidence on 2026-12-13

- [x] Trace G-FCST-1 through the coverage filter. Mark **ff-wp-08-w8c.9**
  in progress. Distinguish a failed CAS read from opaque publisher bytes.
- [x] Check same-source releases in publication order. Verify SHA-256
  before accepting coverage or reusing a snapshot witness. Stop at the
  first covering release. Keep the legacy list usable before first registration.
- [x] Remove the earlier of two releases from a private fixture. Check
  a registration between releases, an unrelated source and a repeat import.
- [x] Verify refusal 218, the unchanged head and refusal 222 after
  restoring the original bytes. The focused registry suite passed at `8e8e769`.

## Forecast question identity on 2026-12-13

- [x] Review the shared-price calculation, forecast retry and their callers
  at `20ec721`. Check ready work and mark **ff-wp-08-w8c.8** in progress.
- [x] Reproduce the JSON preview, wrong caller map, ID-only retry and
  conflicting batch retry failures. A wrong map advanced head 2 to 4.
- [x] Omit the map on a later batch after a covering publication.
  Confirm that the old code admitted both records.
- [x] Check both publication boundaries with and without a caller map.
  Validate all bootchain questions before writing the first batch.
  All 342 ledger unit tests passed at `075dc2d`.
- [x] Verify the question before preview or publication. Keep principal,
  study and legacy reads intact. Ignore files left before a journal append.
- [x] Exercise both question forms and both modes, check bytes and journal
  head on refusal, then recover by ID without a caller map.
  All 71 registry tests and the CLI regression passed at `8e8e769`.
- [x] Fix the redundant unit expression Clippy reported in the concurrent
  publication branch. Strict CLI and ledger Clippy passed on `8e8e769`.
  Compare 147 files with the worker receipt.
- [x] Run 90 Week 1 tests, 11 bootstrap and 13 capture controls on a
  complete source export of `8e8e769`. The initial partial export lacked
  the selection document and registry fixtures. All passed on the full export.
- [x] Repeat the M0 inventory and its ten tests. Dispatch remains 57/59.
  Twelve of 24 planned gates have slots and six have exports.
- [x] Run the CLI and ledger targets at `8e8e769` with 509 passes across
  32 targets. Exclude only `labruntime::protocol_seeds_0_999`. The earlier
  `075dc2d` run stopped during that test. Only the separate run above completed it.
- [x] Run the actual CLI and probe on a private store at `2d1273b`.
  All 58 steps passed, including 25 expected refusals. The store digest
  stayed identical through the four question conflicts.
- [x] Retain the [failures and verified repairs](../docs/delivery/artifacts/a61ac5d91aa77efbef5ba5116d206b707cd4927f855b0a5259e866238ccbd557).
  Close **ff-wp-08-w8c.8**, **.9** and **.10**. B3 found zero problems
  in 715 records. Beads found no cycles or ready items. All 597 unfinished
  non-epics trace to BD-021, BD-115, BD-444 or the R6 decision.
- [x] Verify all 115 tracked artifact hashes and 97 of 97 close reasons.
  All 21 static checks passed on `06b991f`, including the 18 prescribed
  checks plus claims, partners and programs. All 1,120 inputs were present.
  The receipt from trj job `30151538806620718` matched the 19 changed files
  and three verification files. Network checks and DSR qualification remain open.

## Forecast registration retry on 2026-12-13

- [x] Trace register, ledger and resolve from the merged handler through
  the journal and question files. Start **ff-wp-08-w8c.7** after .4.
  - [x] Confirm refusal 218 for a damaged canonical question with a
    valid legacy cache. Check that the journal head stays unchanged.
  - [x] Reproduce exit 8 at `forecast.store.write_questions` with the
    merged handler and a directory in place of the legacy file.
  - [x] Remove the second write in `5315a44`. With that directory still
    in place, compare the retry response byte for byte and check the head,
    saved question, ledger, resolution by ID and confirmed resolution.
  - [x] CLI 148 passed. Strict Clippy passed for CLI and market.
    Retain the [failure and checks](../docs/delivery/artifacts/c96cbb48135dff7574566451316c4bd79c00fefac7a2002ffc122cc37bff295c).
    Close **ff-wp-08-w8c.7**. B3 found zero problems in 712 records.
  - [x] Reuse the [offline process harness](../docs/delivery/artifacts/e1f7f34f8045710cf661ae91840bcf601adb3c56d76ca4a89432bb9ea90dfc5e)
    on `5315a44`. All 55 steps passed, including 22 expected refusals.
    The scratch lockfile and log under target prevented a per-file
    receipt. Recovery of job `30151538806620403` confirmed exit zero,
    acknowledgement and releases. The locked CLI and lint runs above
    have separate source receipts.
  - [x] Verify static checks and graph together with .23 below.

## Shared timber prices on 2026-12-13

- [x] Review .22 and the stand and property valuation paths on
  `b84d6ab`. Confirm an empty ready queue and no dependency cycles.
  Start **ff-wp-05-5uf.23** after .22.
  - [x] Reproduce a trial price hiding an invalid base settlement.
    RCH job `30151538806620395` accepted the one-cent replacement on
    `b84d6ab`. The earlier transfer timed out before Cargo. Recovered
    `30151538806620351` with no execution and all sources released.
  - [x] Validate the supplied stand first. Share repricing between
    saved columns and the property without merging the two cash dates
    in `d5dfe38`. The CLI suite passed on ts1.
  - [x] Parse the same range on both commands. Refuse missing schedules,
    inconsistent marks, malformed ranges and incomplete partitions.
  - [x] Check different base prices, ties, swaps and the 256 trial
    limit. All 20 stand tests passed on `5315a44`, including separate
    settlements at two dates and rounding once per property arm.
  - [x] Rebuild the example on `5315a44`. Recompute 12,001 prices each
    for removals, standing stock, shared property Sawlog and saved S1
    ChipNSaw. Check a further 251 prices starting with unequal quotes.
    Fraction arithmetic and direct endpoints agreed in both orders.
    All 83 reads preserved the store, including 26 refusals. Four
    unchanged report hashes matched .22. Stop the superseded compile
    on `d5dfe38` after the combined revision passed. Recovery of job
    `30151538806620361` confirmed exit 120 and releases. Exclude that
    attempt from the results.
  - [x] On `5315a44` check all 8,000 higher Sawlog prices from $120.01
    through $200 in both orders across eight intervals. All 60 reads
    preserved the store. Ties at $152.33–$152.35 and $152.37 surround
    a one-cent advantage for thinning at $152.36.
  - [x] On `d5dfe38`, market 679 passed with three skipped by default.
    All three passed separately. CLI 148 passed and strict
    Clippy passed for both packages. The four pricing files passed rustfmt.
    The first market and lint requests hit worker capacity before Cargo.
  - [x] Reread changes, document both ties and retain the
    [failure, executable results and replay](../docs/delivery/artifacts/717ee45db2168dd604772d34926ba248fb8df20d300139a9642c0d3bfc533d7e).
  - [x] Close **ff-wp-05-5uf.23**. B3 found zero problems, zero cycles
    and no ready issue. The same four prerequisites cover all 597
    unfinished non-epic items. The export has 94 closed of 712.
  - [x] On `1003e60` all 21 static checks passed. RCH job
    `30151538806620437` saw all 1,120 inputs, accepted all 94 closure
    records and matched 17 file hashes. All 114 retained artifacts
    matched their names. Inventory 10/10 with 57 of 59 M0 verbs
    dispatched. The generated Beads table stayed unchanged. Local
    main and master match. No network checks, push or M1 credit.

## Review and property price sensitivity on 2026-12-13

- [x] Read the .21 changes with their inventory, growth and valuation
  callers on `c1c1598`. The queue had no ready tasks or cycles.
  Start **ff-wp-05-5uf.22** after .21.
  - [x] Reproduce reused column IDs and order-sensitive terms. Both
    regressions failed on the old library while the rounding test passed.
  - [x] Reject reused columns across stands and match quotes by product,
    terminal values by column. Check original terms before any override.
    Handle help and reject unknown flags before creating a store.
  - [x] Share the bounded search. Hold growth fixed, move one quote
    across all stands and retain exact area weighting in `6449e83`.
    All 18 focused tests passed, including five alternating bands.
  - [x] Compare both schedules against direct fraction arithmetic on
    12,001 whole-cent quotes per schedule in both orders. Each schedule
    has a single tie. Confirm every band endpoint with a separate run.
    All 42 reads left the store unchanged, including 13 refusals.
  - [x] Verify saved S1, unchanged base reports and help without writes.
    CLI 148 passed. Market 677 passed and three tests ignored by default.
    Strict Clippy passed for both packages.
  - [x] Run the three dedicated regime tests. The first attempt timed
    out before execution. After release all three passed on ts1.
  - [x] Document both switches and retain the [two original failures,
    results and replay](../docs/delivery/artifacts/2f105e8f6af3f87486083f495e2df9aba479cbe4311e8c15b48a8e2ecc5b4e2d).
    RCH recorded the replay and its source receipt before a release
    timeout. Recovery confirmed exit 0, acknowledgement and releases
    for the original job `30151538806620199`.
  - [x] Close **ff-wp-05-5uf.22** and recheck all 710 records. B3 found
    zero problems, no cycles and no ready tasks. The same four owner
    prerequisites still cover the 597 unfinished tasks.
  - [x] Verify `9533894`. RCH job `30151538806620238` passed 21/21
    static checks and 92/92 close reasons with all 1,119 inputs present.
    Verified 14 file hashes under source receipt
    `e5e8dcfb8595193ea7d102d0089cd9cb8109270f43fe594a7e37d21db9163989`.
    All 112 artifact hashes matched. M0 passed 10/10 inventory tests
    with 57/59 commands dispatched and 6/12 slots exported. Local
    branches matched. This check excludes the four new origin commits,
    network lifts and pins, two-host CI and milestone approval.

## Paired prescriptions across mapped stands on 2026-12-13

- [x] Recheck the four prerequisites at `f3930f8`. No ready items or
  cycles. Start **ff-wp-05-5uf.21** after .17 and .20.
  - [x] Reproduce missing dated quantities on `f3930f8` with the process
    test. Match live projection activities to the saved explanation and
    opening identity on both single and mapped inventory reads in `510d001`.
  - [x] Bind both cubic projections to each opening and the common cut.
    Keep the projection free of prices. Refuse incomplete coverage,
    unsupported terms, invalid horizons and incompatible projections.
  - [x] Apply one set of stumpage, cost and terminal stock assumptions.
    Retain stand-specific payments, activity dates and validity.
  - [x] Weight exact DCF results by sealed areas before rounding each
    total to cents. The unequal-area test yields 19,868 cents for A.
    Rounding each per-acre value first loses one cent.
  - [x] Build the two-stand example. The first run refused S2 with 143.
    Use 13 inches in `5d3cb62` and keep the 14-inch refusal in the replay.
    Check the S1 result against the saved-column calculation.
  - [x] Reverse the arms, change inventory and closing prices, recompute
    with fractions and compare store bytes across 18 reads. Four pairs
    matched byte for byte, one read checked S1 and nine refused cleanly.
  - [x] Run all market targets on `510d001` with 674 passes and three
    dedicated gates ignored. The sole follow-up changed the CLI demo.
    All 148 CLI tests and strict Clippy for both packages passed on
    `5d3cb62`. Document usage, assumptions and the price reversal.
  - [x] Close **ff-wp-05-5uf.21** on the [commands, source receipts,
    results and replay](../docs/delivery/artifacts/fc97bfe9fc7309e621a4eaffef11bc979df055b696e144688c1902cb4ced6560).
    These supplied Sim projections lack shared harvest constraints,
    field calibration and independent acceptance. No policy or M1 claim.
  - [x] Recheck all 709 Beads. B3 found no problems. Zero cycles, zero
    ready, 597 unfinished tasks under the same four owner prerequisites.
  - [x] Verify evidence revision `a354a7e`. RCH job `30151427976331355`
    passed 21/21 static checks and 91/91 close reasons. All 1,119 inputs
    were present. All 18 changed file and runner hashes matched receipt
    `b1ff8aa6418134954ff7c7c1f71cda7c8a92191179a9e13632b2edc6d40570e5`.
    Verified 111 artifact hashes. M0 inventory passed 10/10 tests with
    57/59 commands dispatched and 6/12 slots exported. No planning table
    changes. Local main and master matched. Network pin and lift checks,
    two-host CI and publication remain outside this verification.

## Standing timber by product on 2026-12-13

- [x] Recheck `5fcb499` and ready work. No ready tasks or cycles.
  Start **ff-wp-05-5uf.20** after .19 and .17. The CLI discards the
  compiler product split when it computes opening volume.
  - [x] Reproduce the gap with the real executable. RCH job
    `30151252805419018` failed on the missing product mix at the original
    opening, with the new test over `5fcb499`.
  - [x] Include six products on volume reads only in `23351d8`. Regenerate
    the help table and match the full table hash after same-job recovery.
  - [x] Compare inventory to a saved column at the same opening. Check
    overall volumes, quantities, ordering and partial coverage.
  - [x] Check empty products, diameter thresholds, measured cruise,
    unequal stand areas and repeated quantities.
  - [x] Reuse exact physical volumes and the registered acre. Keep
    pricing outside growth and sum before rounding once per product.
  - [x] Read the verified Sim inventory from the example. Price a
    selected stand per acre or a complete ownership over its mapped area.
  - [x] Refuse partial ownership, missing quotes, malformed inputs and
    overflow. Test explicit zero, rounding ties and order invariance.
  - [x] Exercise fresh processes, independently recompute cents and
    check for writes. The first replay caught a mismatch in GIS area
    decoding on the first complete ownership. Read the existing integer
    field in `da4cf9e` and pin pooled rounding to 58,505 cents for two
    identical 900 m² stands. The same script checked 24 reads, including
    10 refusals and seven byte-identical pairs, without a store change.
  - [x] Replace unnecessary clones in market tests in `2b9e431` after
    strict lint flagged single-element slices and copyable evaluator IDs.
  - [x] Recheck all CLI and market targets and strict lint on `2b9e431`.
    CLI 147 passed, market 673 passed, zero failures. Three dedicated
    regime gates ignored. Strict Clippy passed for both packages.
  - [x] Document both scopes, missing quotes, zero and the S1 result.
  - [x] Close **ff-wp-05-5uf.20** on the [commands, source receipts,
    results and replay](../docs/delivery/artifacts/c4f963fd8cfad553067ebd4d42e7249b5e8221e5f59ff6385f620fafb1c3c72e).
    This is a simulation with hypothetical prices. No field validation,
    realized income, independent audit or milestone claim.
  - [x] Check the graph after closing. B3 found zero problems across 708
    records. No cycles or ready tasks. The 597 unfinished tasks still
    depend on the registered build hosts, source approvals, M1 activation
    or the R6 reference decision. No prerequisite changed.
  - [x] Verify evidence commit `57c149a`. RCH job `30151427976331305`
    passed 21/21 static checks and 90/90 close reasons. All 1,119 inputs
    were present. Verified 26 source and runner hashes against receipt
    `270ea118443c2f114b684326319ef60aab29e1dc8faaea0a548cd82a97e6ace1`.
    All 110 retained artifact hashes matched. M0 inventory passed 10/10
    tests, with 57 of 59 commands dispatched and 6 of 12 slots exported.
    The planning table was unchanged. No network pin or lift validation,
    two-host CI receipt or remote publication in this pass.

## Ownership inventory on 2026-12-13

- [x] Recheck `c0c2887`, the live queue, the CLI and plan §§14.4 and
  14.7. Zero ready Beads and zero cycles. Start **ff-wp-05-5uf.19**
  after .18. B3 passed with 707 issues and 624 plan Beads.
  - [x] Job `30150186026140889` on the original CLI reached the missing
    coverage assertion after sealing and loading a 1,300 / 500 m² split.
  - [x] Check unequal weights and a second fixture with a shared 400 m²
    face. Job `30150186026140898` passed both process tests.
  - [x] Connect the registered acre and checked GIS areas to the stand
    density and product-volume kernels in `7d54e84`. Verify the sum of
    bounds, requested order and units. Volume was 3,702.454 ft³/ac,
    representing 1,646.813 ft³ over both stands.
  - [x] Withhold the ownership result on partial coverage. Two equal
    areas with 16 and zero measured trees/ac produced 8 trees/ac.
  - [x] Refuse duplicate area, mixed cuts and duplicate cruises.
    Changing one diameter changed basal area and volume while tree
    density and the other stand's inventory stayed fixed.
  - [x] Update the contract, README and changelog. Recover generation
    job `30150186026140891` and verify the full command table digest.
  - [x] Run the committed executable on hz4. Job `30150186026140907`
    matched 140 checked source hashes plus the original CLI contract.
    Verify live help and 27 processes without a test write marker.
    Matched four pairs with fraction calculations. Ownership densities
    were 160, 130, 410 and 220 trees/ac. A missing half returned null
    measurements. All reads and three refusals preserved store contents.
  - [x] Rerun the M0 inventory and all ten tests. There are 57 dispatched
    commands, 24 planned gates and six slots with exports.
  - [x] Job `30150186026140913` passed 146/146 tests on seven CLI
    targets. Despite an RCH telemetry warning the terminal result,
    139 source hashes and contract matched. Job `30150186026140915`
    passed strict Clippy for all CLI targets with dependencies excluded.
    Earlier failed reservations on ts1 and trj receive no credit.
  - [x] Close **ff-wp-05-5uf.19** with the [retained results and replay](../docs/delivery/artifacts/edfb83668fcb1be9929e1de9331a3ac033b588e907ab2018c6fe64698b9b1a32).
    Same-author verification on synthetic stands only. B3 found zero
    problems across 707 issues, 686 tasks and 624 plan Beads. No cycles
    or ready work. The four original roots still cover 597 unfinished tasks.
  - [x] Verify all 109 artifact hashes. Job `30150186026140937` caught
    the missing LB-1 producer label. In `18b87fc` declare both the
    fixtures sealed by the test and the cut read by the CLI. No checker
    or registry changes were needed for this correction.
  - [x] Job `30150186026140944` on `18b87fc` passed 21/21 static checks
    and all 89 close reasons. All 1,119 expected inputs were present.
    The ten changed paths and three verification inputs matched the
    worker receipt. The generated planning table stayed unchanged.

## Retain a measured cruise once on 2026-12-12

- [x] Recheck `24358ee`, the four unmet prerequisites and the actual CLI.
  No ready Beads or cycles. Start **ff-wp-05-5uf.18** after .16.
  - [x] Job `30150186026140817` reproduced REF-218, exit 8 on the
    measured array. Its digest-only control succeeded.
  - [x] Parse and validate Sim points with the existing growth codec.
    Normalize to the same plain digest before building journal records.
  - [x] Identify the publication defect in job `30150186026140815`.
    The unsupported filesystem refused journal writes. The store snapshot
    also caught a newly staged cut, tally and CAS objects after refusal.
  - [x] Check write admission before staging in `1157003`. On the
    original worker, job `30150186026140825` verified REF-245 leaves
    the complete store unchanged and the same preview succeeds.
  - [x] Check conflicts, deduplication, corrections and mixed batches.
    Job `30150186026140831` passed 144/144 tests across seven CLI targets.
    The digest-only and measured submissions produced the same cut and
    record. Missing or corrupt points, replaced records and bad designs
    refused as expected.
  - [x] Replay fixtures from job `30150186026140809` in 27 separate
    processes plus help on `1157003`. Job `30150186026140836` matched
    explicit and retained points for 16 and 40 trees/ac. Both forms
    gave identical inventory, growth and saved columns. Two-year standing
    volume was 232.254 and 1,108.081 ft³/ac respectively. Five refusals
    preserved the store and the old cut replayed after correction.
  - [x] Update the CLI contract, user example and changelog. Regenerate
    the assimilation help. Recover job `30150186026140807` after the
    generated file changed. Its output matched the full table digest.
  - [x] Check live help and close **ff-wp-05-5uf.18** with the
    [retained runs and replay](../docs/delivery/artifacts/c00cad2f549239e62287d7314f233671702874f7412f380679557d1876a4b576).
    These are same-author Sim results with a fixed clock and test storage
    evidence. They do not qualify field use or concurrent writers.
  - [x] Document why the optional input has no dependents. B3 passed
    across 706 issues, 685 tasks and all 624 plan Beads. No cycles or
    ready tasks. All 597 unfinished tasks depend on the same four roots.
  - [x] Job `30150186026140838` reported a complex tuple in the existing
    verb test. Keep the compile-time bound of 21 rows and infer its type
    in `fd37fb8`. Jobs `30150186026140844` and `30150186026140845`
    passed strict Clippy on all CLI targets without dependencies and
    repeated 144/144 CLI tests. Each matched 135 source hashes.
  - [x] Verify all 108 retained artifact hashes and pass all ten M0
    inventory tests. The 57 dispatched commands and six exported slots
    in the 24-gate plan do not establish milestone acceptance.
  - [x] Job `30150186026140849` on `fd37fb8` passed all 21 static
    checks, including generated commands and all 88 close reasons.
    All 1,119 expected inputs were present. The 12 changed paths and
    three verification inputs matched the worker receipt.

## Price stored pine on 2026-12-12

- [x] Recheck `7b35c3c` and the blocked graph. No ready tasks or cycles.
  Start **ff-wp-07-i05.6** after the second pickup. The four original
  blockers still account for all 597 unfinished tasks.
  - [x] Capture 19 previous outputs and reproduce exit 2 with empty stdout
    for the new option at `7b35c3c`.
  - [x] Project each day-one closing lot with the supplied Sim rules,
    actual product and green-tonne scale. Verify cut date across splits.
  - [x] Apply the exact factor and round once to cents per tonne. Bind the
    quote to return invoices only. Day 46 deliveries paid $4,544.50 and
    $4,768.00 on day 106, leaving the $225 first payment unchanged.
  - [x] Separate available truck capacity from wood eligible for sale.
    Leave expired or unpriced stock on hand and suppress incomplete rankings.
    Implementation in `06c236a`.
  - [x] Check empty, partial and full returns, stain, rounding, downgrade,
    expiry and open invoices. Match 19 old outputs, 24 distinct controls,
    a repeat and eight invalid calls with empty stdout and exit 2.
  - [x] Recompute trips, custody, invoices, dated payments and the paired
    value bounds with integer, fraction and decimal arithmetic. At day
    52 the lower bound was $14.47. At day 64 the upper bound was −$22.09.
  - [x] Run the episode, market and shared gym regression suites.
    All 22 tests in the episode example passed, including both rounding
    directions and the 52/53, 63/64, 90/91 and 180/181 transitions.
    Job `30150186026140750` passed 290/290 across 20 targets.
  - [x] Run all targets in the three packages on `06c236a`. Job
    `30150186026140769` passed 1,265 across 101 targets. Run the three
    skipped market tests explicitly. Job `30150186026140778` passed
    all three. Both receipts matched all 355 checked files.
  - [x] Compare unchanged wood and declining value on all 669 net-60
    dates. The fixed quote favors harvest through day 188. With decline,
    51 favor harvest, 11 overlap, 27 favor hold and 580 are incomplete.
    Days 671–729 with day 730 as the payment input all leave expired wood.
  - [x] Document the assumptions, results and missing salvage market in
    the [example](../README.md#what-if-stored-pine-loses-value), CLI
    contract and changelog. Exercise the documented JSON selection.
  - [x] Close **ff-wp-07-i05.6** with the [retained output and checks](../docs/delivery/artifacts/4fbe8ec8904660ede1b51943bda2ef4a178667a8e899f6f76b340ff6d928a04d).
    Job `30150186026140787` matched the direct day-46 run and verified
    the paired dates and the remaining 59 days against `06c236a`.
    Same-author replay only. No field or sealed evaluation.
  - [x] B3 found no problems across 705 issues, 684 tasks and all 624
    plan Beads. Zero cycles or ready work. All 597 unfinished tasks
    still depend on the host pair, source approvals, M1 or R6 decisions.
  - [x] Job `30150186026140755` on trj reproduced the ts1 results.
    All 74 shared output lines matched, including the ordered hash of
    the 669 JSON outputs. Both workers acknowledged completion and
    released their resources. This does not establish a dsr host pair.
  - [x] Verify all 107 evidence digests and the unchanged plan table.
    M0 inventory tests passed 10/10. Six of 24 planned gates have
    exports. No milestone status changed.
  - [x] Run the 21 static checks on `e29b39f`. Job `30150186026140793`
    passed all 21, including 87/87 closure records. All 1,119 scanned
    inputs were present. All 12 changed or supporting hashes matched.

## Collect stranded timber on 2026-12-12

- [x] Recheck `15e129c`. No ready work or cycles. The same four roots
  account for 597 unfinished tasks. Mark **ff-wp-07-i05.5** in progress.
  - [x] Reproduce the missing return pickup and capture previous outputs.
    Job `30150186026140664` captured 11 results. The return option exited
    2 with empty stdout.
  - [x] Bound the return date and payment, including open invoices.
  - [x] Calculate each shift separately using its actual calendar month.
  - [x] Carry the first closing custody into the return in original lot
    order. Reconcile two splits, ancestry, cut dates and unused capacity.
    Run the market's `check_replay_extension` across the two snapshots.
  - [x] Invoice final custody exits once each at actual acceptance.
    In job `30150186026140670`, 14 trucks on day two collected the
    last 1,050 tonnes. The new $3,150 invoice was due and paid on day 62.
  - [x] Verify the shared settlement change. Job `30150186026140668`
    passed all 137 tests across 11 gym targets.
  - [x] Exercise zero, partial, exact, unneeded and infeasible shifts,
    late payments, unpaid amounts and invalid dates. Job `30150186026140681`
    checked 26 distinct controls, one repeat, 11 refusals and all 11 prior
    output hashes. The direct command and the replay matched byte for byte.
  - [x] In the same run check 669 return days against integer trips and
    decimal discounted cash. With 75 tonnes sold on day one and the rest
    paid 60 days after pickup, harvest led on days 2–188, the intervals
    overlapped on 189–428 and hold led on 429–670. Costs and wood condition
    stayed fixed. This comparison has no live or sealed qualification.
  - [x] Run the episode, market and shared gym regression suites. Recovered
    job `30150186026140680` by its original ID with exit 0, acknowledgement
    and release. 268 passed, zero ignored. Recovery lacked a per-file receipt.
  - [x] Update the README, CLI contract and changelog at `c4ea979`.
  - [x] Pin the four days on either side of both transitions at `cba5ac6`.
  - [x] Retain the [results and replay scripts](../docs/delivery/artifacts/339fa61270d6c2c50f17f0ec1777f6e06efd775983629f72c0b36ff8d81efc5a)
    and close **ff-wp-07-i05.5**. The executable replay matched 355
    tracked files and one runner, including the CLI contract at the base
    before its documentation update. All four completed jobs have terminal
    acknowledgements, released sources and retired trees.
  - [x] Correct the missing acceptance field. The B3 check after close
    passed with 704 issues, 683 tasks and all 624 plan IDs. 86 closed,
    614 open, three active, one blocked. No ready work or cycles. The
    same four roots still account for all 597 unfinished tasks.
  - [x] Reopen after the whitespace check caught an empty final line.
    Preserve the exact verifier, append its end marker, check the revised
    artifact digest and reclose with that digest.
  - [x] Rerun the example including the four new cases. The full rerun
    hit CPU and disk admission limits before tests started. On `ts1`,
    job `30150186026140709` passed all 18 example tests at `cba5ac6`
    including both sides of both transitions. No ignored tests. Confirmed
    355 source hashes, terminal acknowledgement and release. These 18
    overlap the original 268. The remaining targets were unchanged.
  - [x] Verify all 106 tracked evidence filenames against BLAKE3 and
    confirm that the generated plan table is unchanged.
  - [x] Verify `552139f` with job `30150186026140713`. All 21 static checks
    passed with all 1,119 scanned inputs present and 86/86 closure records
    accepted. The 12 changed or supporting file hashes matched, including
    the frozen tracker. Confirmed terminal acknowledgement and release.

## Haul the guarded harvest on 2026-12-12

- [x] At `c61d033`, confirm zero ready tasks and no dependency cycle.
  Open **ff-wp-07-i05.4** in progress. The episode delivers both lots in
  full without consulting the existing whole-trip capacity calculation.
  - [x] Reproduce the missing option and capture seven existing scenarios.
    Job `30150186026140631` got exit 2 with empty stdout for `--fleet`.
  - [x] Share one truck shift across actual commercial lots. Preserve the
    green-tonne basis, original harvest and explicit whole-trip assumptions.
  - [x] Split the load at the capacity limit. Keep the remainder in
    custody with its original cut date and exclude it from invoices.
  - [x] Reuse payment dates, the guarded score and its incomplete-value
    rule. Report the unused capacity and actual delivered and unsold totals.
  - [x] Test the one-minute queue boundary, both split positions, one
    exact lot, no trucks, infeasible trips, late and open invoices, invalid
    inputs and nonbinding parity. At `5dd82de` jobs `30150186026140636`
    and `30150186026140642` passed 137 gym and 14 example tests.
  - [x] At `2ebd114` verify the delivery event and its original cohort
    before applying a payment date. Keep the full-sale custody check.
  - [x] Rerun with the truck, custody and delivery-invoicing suites. Job
    `30150186026140649` passed all 197 tests across 15 targets, none
    ignored. This count includes the earlier 151 tests.
  - [x] Recheck the compiled example with integer trips and decimal cash.
    Job `30150186026140651` matched 22 distinct cases, one exact repeat,
    11 refusals and all seven previous output hashes. At 43 trucks, a
    queue increase from 10 to 11 minutes left 1,050 tonnes at the landing
    and reduced nominal paid receipts from $9,600 to $6,450. No winner.
  - [x] Compare 355 input hashes on each final job plus the replay script
    on the second. Confirm both terminal acknowledgements and releases.
  - [x] Document usage and limits in the README, CLI contract and changelog.
  - [x] Close **ff-wp-07-i05.4** with the [results and replay scripts](../docs/delivery/artifacts/5df06a878ebfdb66af83f345e223bde9d30675450dfe1f2226117207d2af2f4e).
    B3 found no problems in 703 issues, 682 tasks and 624 original plan
    items. 85 closed, 614 open, three active and one blocked. No ready
    tasks or cycles. All 597 unfinished tasks trace to BD-021, BD-115,
    BD-444 or `ff-wp-00-a5b.1`. Their prerequisites are unchanged.
  - [x] At `514b1dc`, job `30150186026140655` passed 21/21 static checks
    with 1,119 scanned inputs present and all 85 closure records accepted.
    Confirmed 12 source and supporting file hashes, terminal acknowledgement
    and release. The three changed Rust files passed the pinned rustfmt.
  - [x] Check the remaining milestone gaps. All 105 retained artifact
    filenames match their BLAKE3 digests. All 10 M0 inventory tests pass.
    Static placement covers 57/59 commands. Of 24 planned gates, 23 are
    defined, 12 have slots and six slots have exports. Counting exports
    does not verify the underlying runs. The generated plan table is unchanged.

## Value the timber left after each prescription on 2026-12-12

- [x] Recheck `6e371db`. No ready tasks or cycles. Trace the last volume
  balance and the separate manual residual values in the stand example.
- [x] Mark **ff-wp-05-5uf.17** active after the cruise and price-band work.
  - [x] Reproduce the missing stock comparison on the existing two-year pair.
    Job `30150186026140512` rejected the new input as an unknown field.
    Job `30150186026140523` passed the same test with the adapter.
  - [x] Verify saved step digests, volume continuity and terminal product
    quantities. In job `30150186026140547` the CLI rejected eight rehashed
    mutations without writing to the store. All 129 CLI tests passed.
  - [x] Price closing volume in exact cents per hundred cubic feet. Job
    `30150186026140518` passed all 11 stand cash tests including half-cent
    boundaries, missing quotes, invalid volume, overflow and zero stock.
  - [x] Bind the non-timber residual, quotes and balances to the valuation
    in `36d91d8`. The fixed and stock paths gave identical payments and
    values for equivalent marks, with distinct valuation digests.
  - [x] Repeat both prescriptions in reverse order with only the world
    and two columns. Rebuild every payment and discounted value at two
    and 49 years. Recover the original fixed-value digests. Reject four
    invalid scenarios and keep all 15 store files byte-identical.
  - [x] Reuse the bounded price search in `53ddb46`. Job
    `30150186026140552` independently enumerated 12,001 closing and
    12,001 harvest quotes with exact fractions. With the other quote
    at $45 per 100 ft³ of ChipNSaw, holding first leads at $37.58 of
    closing value and thinning first leads at $52.27 of harvest value.
  - [x] Check the two searches and replay controls together. Job
    `30150186026140560` passed 40 CLI process, three example, 24 growth
    and 12 stand cash tests. Matched 310 input hashes and verified release.
  - [x] Keep both switch prices in the example test at `2adea19` and
    update the user guide, contracts and unreleased changes.
  - [x] Retain the [test output and independent replay](../docs/delivery/artifacts/c0b8645f038717f544e46f4f369434b51319ee322274f4e494749213cc82e539).
    After sync, B3 reported zero problems for 702 issues, 681 tasks and
    624 original plan items. 84 closed, 614 open, three active, one
    blocked. No ready tasks or cycles.
  - [x] Rerun all CLI targets including the new boundary assertions.
    Job `30150186026140572` passed 129/129 across seven targets, none
    ignored. All 310 hashes matched `2adea19`. Verified acknowledgement
    and release. These tests overlap the earlier runs.
  - [x] Trace the 597 unfinished tasks through their dependencies. They
    still lead to BD-021, BD-115, BD-444 and `ff-wp-00-a5b.1`. Only
    the local host is registered. Real capture, M1 activation and the
    owner decision on the two R6 references remain outstanding.
  - [x] Reopen after job `30150186026140583` at `277817d` passed 20/21.
    The public volume helper failed `check-claims` for taking a bare
    float. Keep the check and registry unchanged. Use `VolumeFt3Ac` at
    both settlement sites in `077c459` and cover the domain and exactness.
  - [x] Verify the typed API. Job `30150186026140600` passed
    `check-claims` across 3,911 functions. Job `30150186026140602` passed
    all 79 affected tests. Job `30150186026140597` reproduced both price
    ranges, both horizons and all printed digests and refusal cases.
  - [x] Reclose with the [typed settlement results](../docs/delivery/artifacts/844ec1fe149c3b03e44523b0a0b6932c5b9ccabd3059f0dd11568c567ca326e1).
    Matched 310 source hashes on all three runs and the independent
    program on the replay run. Verified terminal acknowledgements and release.
  - [x] Rerun all CLI targets at `077c459`. Job `30150186026140620`
    passed 129/129 across seven targets, none ignored. All 310 hashes
    matched, with terminal acknowledgement and release.
  - [x] Verify the graph after reclosure. B3 again found zero problems.
    Counts unchanged, export in sync, zero cycles and zero ready tasks.
  - [x] Run all 21 static checks on `9ec37d4`. Job `30150186026140623`
    passed all 21 with all 1,118 scanned inputs present and 84/84 closure
    records accepted. Matched all 21 changed or supporting file hashes,
    including the frozen tracker copy. Verified acknowledgement and release.

## A measured opening for a Sim stand on 2026-12-12

- [x] Recheck the queue at `717f151`. No ready work, no cycles. Keep the
  host, capture, M1 and R6 decisions with their existing owners.
- [x] Start **ff-wp-05-5uf.16**. Trace the gap from a verified CruisePlot
  record to the separate hand-written opening trees in the Sim adapter.
  - [x] Run the new public process test against the original CLI. Job
    `30150186026140424` stopped at inventory show with exit 8, missing trees.
  - [x] Bind a stand to a visible, active record in its own verified cut.
  - [x] Verify the canonical tally hash, design, visited point count, measured
    heights and cohort year. Refuse ambiguous or missing inputs.
  - [x] Use the R1 kernel for fixed plots and prism points. Job
    `30150186026140429` passed the identical test with the adapter in
    `8a03255`. Inventory and projection agreed at 212.5811 ft³/ac for the
    fixed plots and 487.2000 ft³/ac after the prism correction.
  - [x] Exercise replacement, future and obsolete references, prior cut
    replay, independent expansion arithmetic and cold saved explanation.
  - [x] Document the P-8 input, stand assignment, one-cohort assumptions
    and limits in the README and CLI contract.
  - [x] Match the 158 README observation bytes to the CLI test. Select a later
    growth boundary, admit an empty visit and refuse an all-skipped sample,
    a future cohort and duplicate assignments. Project with conversion cards.
  - [x] Run all CLI targets at `58c0a5f`. Job `30150186026140436` passed
    128/128 across seven targets, none ignored. Verify 309 source hashes,
    terminal acknowledgement, source and pair release and tree retirement.
  - [x] Close with the [before and after evidence](../docs/delivery/artifacts/8b0d444a8ab8b5000762822d79a6c30e7cb4bc516b7611efca94b323260193fc).
    The export is in sync. B3 found no problems across 701 issues, 680 tasks
    and 624 planned Beads. 83 closed, three active, one blocked, 614 open.
    No ready items or cycles. No change to the qualification dependencies.
  - [x] Check the underlying BD-161 suite separately. Job
    `30150186026140426` passed 24/24 on the unchanged growth code at
    `717f151`, including R1 regeneration. Verified 624 source hashes against
    the current checkout, terminal acknowledgement and release.
  - [x] Check all growth targets on `6b56820`. Job `30150186026140471`
    passed 508 tests across 28 targets, including the same 24 above.
    Zero failed. The normal run skipped the four explicitly ignored recovery,
    roll-forward and two simulation-based calibration gates. Verified all
    624 source hashes, terminal acknowledgement and release.
  - [x] Run 21 static checks on `6b56820`. Job `30150186026140452` passed
    all 21 with all 1,118 scanned inputs present. All 83 closure records
    passed. Verified the source receipt and release. Local main and master
    matched at the tested revision.
  - [x] Trace the remaining 597 non-epic issues through unfinished blockers.
    BD-021 reaches 591, BD-115 reaches 478, BD-444 reaches 245 and
    `ff-wp-00-a5b.1` reaches one. These counts overlap. The four roots and
    their descendants account for every unfinished task.

## Inventory corrections on 2026-12-12

- [x] **ff-wp-05-5uf.15** Trace the registered supersede behavior. The
  existing Rust writer could cite a prior record, but the CLI always appended
  an unrelated event. The shared batch path already protects the head.
  - [x] Add a fresh-process correction test to the existing forest suite.
  - [x] The original handler on `cc3a069` refused the new preview with
    218/exit 8. Job `30150186026140365` returned one failed test, 36
    filtered, after same-job recovery.
  - [x] Validate strict envelopes, replacement bodies and committed growth
    record targets against the selected cut. Check a mixed batch as a unit.
  - [x] Share preparation and expected-head publication with the Rust writer.
  - [x] Match the preview to the committed citation. Reopen the journal,
    verify all four bodies and rebuild cuts with one, three and four records.
    Check stale, missing, duplicate and superseded targets. Verify the store
    after each rejected input, including nested projections and oracle data.
  - [x] Run the full forest verb suite. Job `30150186026140370` passed 37/37.
    Update the CLI contract and README with one correction workflow.
  - [x] Retain the [before and after results](../docs/delivery/artifacts/0e0208b9b915163cce631ea1edf6eb832b94c5e322df960e9d3a9d006af1a74f)
    for `c55f094` and close the issue. Both builds left the test parent
    directories under `target/`. RCH confirmed each original job and released
    its resources on recovery. Neither provided a per-file receipt.
- [x] **ff-wp-09-zki.3** Compare the actual response with generated help.
  The help promised a new projection and effective sample size.
  - [x] Describe the actual result, empty `ess`, how to identify the record,
    the canonical replacement and refusal 238 in the public verb row.
  - [x] Regenerate from that row. Job `30150186026140371` checked all four
    artifacts. One generated leaf changed. Compare the 71 source rows and
    check the unchanged placement. The M0 inventory passed 10/10, with 57
    public commands and six slots with exports out of 24 planned gates.
  - [x] Rerun the suites at `57943cc`. Job `30150186026140374` passed
    37 forest and 15 read-command tests. Recovered exit 0 for the same
    directory difference. No per-file receipt for the suite.
  - [x] Compare the compiled help at `c5e3c58` with generated text. Job
    `30150186026140388` verified all 57 public names, kinds and help pages.
    All 14 unavailable names stayed out of discovery. Earlier standalone
    jobs that lost disk telemetry contributed no passing result.
  - [x] Retain the [inventory help and all command hashes](../docs/delivery/artifacts/1c92ba9a7cb76c834718f36cc6e11d108979bdeb6d2832506201f73ab5b67cb2)
    and close the issue.
- [x] **ff-wp-09-zki.4** Trace the three missing receipts to the two
  directories created inside each checkout by the forest test helper.
  - [x] Use Cargo's integration-test scratch area on the build volume.
    Create each store privately and exclusively. Retry only a name collision.
  - [x] Exercise two live stores with the same label. Verify permissions
    on Unix, cleanup of the second store and survival of the first marker.
  - [x] Run every CLI target. Job `30150186026140381` passed 126/126 but
    exposed two more source directories. Share the helper with the forecast
    and saved rotation fixtures. Stop removing an existing forecast path.
  - [x] At `c5e3c58` job `30150186026140387` passed 126/126 again across
    seven targets, including all 38 forest cases. Verified 353 source hashes,
    direct terminal acknowledgement and release. Close with the
    [full results](../docs/delivery/artifacts/dd74addd324c12abb59b3ea75b3be8fa4bfc13560afd06e141865aabec9e0c10).
    The formatting differences in `m0_verbs.rs` are identical to the baseline.

## Harvest volume and market response on 2026-12-12

- [x] Recheck `br ready`, dependency cycles and `bv --robot-next` at `f8b3b68`.
  No ready work or cycles. Preserve the host, source and M1 prerequisites.
- [x] **ff-wp-07-i05.3** Trace the gap from the §19.7 response example to the
  guarded pair. The current sale holds price fixed for every quantity.
  - [x] Read one commercial ingress, validate the product and green mass
    coordinate, and exclude waste and payments from the flow calculation.
  - [x] Apply the full five-member family to the extra flow over holding.
    Keep exact prices and round once to cents per tonne for each contract.
  - [x] Keep the physical history and continuation fixed. Reconcile both
    measured invoices and actual payment days separately for each member.
  - [x] Check a strict reversal, overlap, a stable ranking, ties to even,
    missing receipts and prices below one payable cent.
  - [x] At `cc3a069`, 11/11 example and 454/454 gym tests passed. Of 78
    compiled calls, 32 matched earlier data bytes, one returned help, 29
    refused and 16 provided 80 prices. Independently replay all five members
    each time. Confirm 59 complete, 15 unpaid and six without a positive quote.
  - [x] Document one reproducible result and its limits. Verify the
    [retained results](../docs/delivery/artifacts/b9fb072970229d7306c9d57613e4ff4e548ef490a288a9378d96fba2ce1a0360)
    and close the issue.
  - [x] Reconcile all four closures with their BLAKE3 files. Preserve the
    original 696 rows. After filling in the new acceptance fields, B3
    reports zero problems for 700 issues and 624 plan entries. There are
    82 closed, 614 open, three in progress, one blocked, no ready issues
    and no cycles. The export is in sync.
  - [x] On `3b66aa6` all 82 close reasons passed. The artifact check refused
    the missing declarations on `ff-wp-09-zki.3` and `.4`. Record their
    actual registry and binary use. Link both to the inventory correction
    and link that correction to the verified cut it consumes. B3 passed again.
  - [x] At `30ac6c9`, job `30150186026140406` passed all 21 static checks.
    It found all 1,117 expected inputs and verified all 82 close reasons.
    The receipt matched the 18 changed files and three verification inputs.
    Confirmed release and the local `main` and `master` mirror. No push,
    registered-host CI verdict, production capture or M1 activation.

## WP-00 follow-up coverage on 2026-12-12

- [x] **ff-wp-00-a5b.5** Reproduce the failure on the real tracker. The test
  expected 31 children. The tracker on `684f0f1` had the 31 plan issues and
  `ff-wp-00-a5b.3`. The test also looked for undeclared follow-ups by an empty ID.
- [x] Compare the sorted plan IDs with BD-001 through BD-029, BD-626 and BD-627.
  Keep all the implementation and consumer assertions.
- [x] Check every child's declarations using the same identifier as the checker.
  Leave the production rules and registry intact.
- [x] Add negative cases for a missing member, a duplicate replacing it, and
  a follow-up with no declaration.
- [x] Run the complete xtask library on both tracker snapshots. Job
  `30150186026140289` failed only the count assertion on 32 children. With
  the fix in `785a05b` and 33 children, `30150186026140310` passed all 1,156
  tests. RCH recovered exit 0 after the retained lookalike fixture blocked
  the file comparison. Job `30150186026140316` repeated all 23 artifact
  tests on the committed fix and matched 274 source hashes.
- [x] Verify the [retained result](../docs/delivery/artifacts/c45706639810c141ab58178a078078fb1e93d62f64d4325e17028dd4c87c1b1f)
  and close the Bead. B3 validated 696 issues with zero problems. 78 closed,
  614 open, three in progress, one blocked. No ready tasks or cycles.
- [x] Run the repository checks on `fba6a48`. Job `30150186026140321` passed
  all 21 static checks, including all 78 close reasons. All 1,115 expected
  inputs were present. The receipt matched the 14 changed files and three
  verification inputs. The seven edited Rust files have no new rustfmt
  differences. The existing formatting difference in `ci_e2e.rs` remains.
- [x] Repeat standalone lift replay after stopping the earlier attempt on trj.
  Job `30150186026140311` verified all seven lifts on `785a05b`, with zero
  candidates or unchecked lifts. RCH recovered exit 0 after the origin mirror
  under `target/` prevented a file receipt. No milestone record was made.
- [x] Rerun the M0 inventory and its ten tests. All passed. Of 24 planned
  gates, 23 are defined, 12 have slots and six have unverified exports.
  The three direct dependents of BD-021 are BD-029, BD-030 and BD-120.
  Its 591 unfinished descendants include issues with other blockers.

## Payment dates and the harvest decision on 2026-12-12

- [x] Recheck the graph at `ca7c205`. No ready issues or cycles. Trace existing
  annual cash dates, contract settlement, the frozen table and paired discounting.
- [x] **ff-bd-021-6mo** Check live retrieval and lift replay on RCH.
  Job `30150186026140217` verified both live pins with zero unchecked.
  On `ca7c205`, the first fixture run in `30150186026140256` reached workspace
  testing after all 22 checks including lift replay passed. Stopped this
  superseded run during the first workspace test step. The full workspace,
  owner setup and actual two-host run remain open.
- [x] **ff-wp-00-a5b.4** Check the two host roles when comparing CI receipts.
  - [x] Exercise the compiled comparator with real notes, including two reruns
    from one host, two local hosts, a registered pair and a different revision.
    Job `30150186026140265` on the original code accepted the same host twice.
  - [x] Use the host registry in the named commit. Share commit, tree, lock
    and internal consistency checks with the first-parent verifier.
  - [x] Test inconsistent receipts. Keep output hashes diagnostic and the
    independent single-receipt pre-receive rule intact.
  - [x] Document the comparison boundary and retain positive and negative results.
    On `684f0f1`, job `30150186026140271` passed 39 CI unit tests and the compiled
    comparator test. [Retained output](../docs/delivery/artifacts/47c7d5611e151461aa20c4004b5eece2c268791e884bdc9db724389cf1e3fe6f).
- [x] **ff-wp-07-i05.2** Let the operator supply a settlement day per lot.
  - [x] Preserve original quotes, obligations, due dates and default output.
  - [x] Send each distinct settlement through the corresponding contract.
  - [x] Share the annual discount basis with both arms and the frozen model.
  - [x] Check a timing reversal, a split settlement and a single unpaid balance.
    At 300 cents per tonne and 10%, harvesting leads by $440.03–$975.58 with
    payment on day 61. Holding leads by $538.84–$1,074.39 on day 730.
  - [x] Exercise input boundaries, help and unsuccessful invocations.
  - [x] Recompute cash and paired bounds independently from the dates. Job
    `30150186026140228` exposed an extra cent from subtracting rounded intervals.
    Net the dated cash lines before rounding. Keep the original assertion.
  - [x] Recheck downstream tests and deterministic JSON on `1ccb8fc`. All 454 gym
    tests, eight example tests and 51 CLI calls passed. A separate 72-digit
    decimal calculation checked all 18 schedules. All 14 earlier data calls
    matched byte for byte.
  - [x] Document the command and limits. [Retained results](../docs/delivery/artifacts/e6d80483a477a288c2d8204c6231a6c267b3138ebcc53c0054759daa7fa692da).
- [x] Verify both BLAKE3 receipts and the graph. B3 checked 695 issues with
  zero problems. 77 closed, 614 open, three in progress, one blocked, zero
  ready, zero cycles. The generated planning table was left untouched.

## Preserve the source receipt after the 519 probe on 2026-12-12

- [x] **ff-wp-00-a5b.3** Clean up only the probe's own temporary repository.
  - [x] Inspect job `30150186026140181` on `e20c63e`. All 18 static checks passed
    but RCH refused the nested probe Git checkout in its temporary directory.
    Recover the same job and verify exit 0, acknowledgement and release.
  - [x] Claim the probe directory with exclusive creation and remove it on scope exit.
  - [x] Test real one-byte drift and an occupied directory with an unrelated marker.
    Job `30150186026140191` passed all 56 verb tests on ts1, including both cases.
  - [x] On `c8b4559`, job `30150186026140194` checked all 71 static rows,
    including seven staged substrate rows. The planted faults triggered 519, 523
    and 525. Both jobs returned direct file hashes and confirmed release.
    [Retained output](../docs/delivery/artifacts/5b9919ae461f8b9d007589787327f4375ff91ad1010e756aea2752134798a665).
  - [x] Flush the closure and check the B3 graph. Zero problems across 693 issues.
    75 closed, 614 open, three in progress, one blocked, zero ready and zero cycles.

## Compare settled harvesting with holding on 2026-12-12

- [x] Recheck br and bv on `5967a7d`. No unclaimed work is ready. Trace §27.9
  through the example, contracts, guarded environment and paired terminal evaluator.
- [x] **ff-wp-07-i05.1** Make the two-lot, guarded policy comparison runnable.
  - [x] Reopen when `check-caps` reports 516 on the original gym argument reader.
    On `6287f70`, job `30150186026140155` passed 17 of 18 checks. Move the
    argument reader and its five tests to the CLI example `episode_value`.
    Restore the original gym entry point byte for byte. Keep the checks intact.
  - [x] Recheck both packages, compare every successful JSON result with the
    earlier run, exercise all refused inputs and verify the corrected close reason.
    On `a1c7d53`, `check-caps` passed over 884 files. The 454 gym tests and
    five CLI example tests passed. Job `30150186026140174` matched all 14 JSON
    outputs byte for byte, returned help once and rejected eight invalid inputs
    with exit 2 and no stdout. [Retained CLI results and replay commands](../docs/delivery/artifacts/92121fc32ea27ab8bb29a125f7164b34309df595347df65bc2b7f62f2a91d9f6).
  - [x] Exercise the original executable with a price. Job `30150186026140056` on
    `5967a7d` ignored the quote. Job `30150186026140170` on the restored gym entry point reproduced the same
    nine lines of partial output and the same report digest.
  - [x] Share the guarded example code with all eleven consumers. Keep one implementation.
  - [x] Settle each actual lot from an explicit per-tonne quote. Retain the unpaid alternative.
  - [x] Compare both guarded histories using the same frozen stock and age model.
  - [x] Report actual operating cash, obligations, ending forest, paired range and audit status.
  - [x] Reproduce a cash versus total reversal. Check a price with unresolved ordering,
    a clear harvest advantage, absent payment, open planting duty and invalid inputs.
  - [x] Check replay, all shared tests, the executable and independent arithmetic.
    Job `30150186026140050` passed 177 tests in 14 suites. All five new example
    tests also passed in the full suite. The check at 230 cents reproduced a cash
    lead of 36,000 cents and a total difference of [−207,000, −142,200] cents.
    For a paid quote p the endpoints are 3,200p − 943,000 and 3,200p − 878,200.
    Check economic results across quotes and identical bytes on the same quote.
    The two arms share a work budget that enters the report digests.
  - [x] Document the exact commands, measured thresholds and supplied-model limits.
  - [x] Retain the original numerical results before moving the argument reader.
    [Earlier run on the gym entry point](../docs/delivery/artifacts/a306ab3911c3dd34220cb04677e1b03e991d0b401c58d517aeae827e13ee100d)
    includes the paid, unpaid and pending examples. On `290fab9`, trj job
    `30150186026140113` verified 177 input hashes. The 23 argument lists, exit
    codes and both streams matched job `30150186026140062` on vmi1293453.
    The earlier job needed same-ID recovery after a test-only edit.
    This supplies a discovery comparison. The sealed comparison in
    `ff-wp-10-o5t.5`, external calibration and promotion remain open.

- [x] **ff-wp-02-zuc.2** Keep gym tests out of the checkout.
  - [x] Recover job `30150186026140078` at exit 0. Confirm all 458 tests ran
    and trace the three source differences to two test directories under target.
  - [x] Give each caller an exclusive private temporary directory. Leave existing paths alone.
    Use one helper for protocol, toy, layout and probe tests in `290fab9`.
  - [x] Check same-label isolation, permissions and cleanup. Clear both test import warnings.
  - [x] Rerun all gym targets and verify the remote source receipt and release.
    On trj, job `30150186026140094` passed 459 across 36 targets with zero failures
    or ignored tests. All 175 gym files and Cargo.lock matched. Terminal acknowledgement,
    release and tree retirement completed. [Retained output](../docs/delivery/artifacts/38ef18303f858057832ec111e3514540cae7b169b51e793b733cc3bf00b193da).
  - [x] Check both BLAKE3 filenames against retained bytes and exported close reasons.
    B3 reports zero problems over 692 issues, with 74 closed, 614 open, three in
    progress, one blocked, no cycles and no ready work. The neighboring socket
    regression `ff-wp-02-zuc.1` was briefly reopened in error and reclosed on its
    verified original artifact. Only its update and closure timestamps changed.

## Verify saved inventory evidence on 2026-12-12

- [x] Check the live queue, M0 interfaces, measurement registry and CELL-EVID append path.
- [x] **ff-wp-05-5uf.14** Verify the observations behind a cut in `44a9137`.
  - [x] Run the new tests on `eaf4870`. Discard the first storage-incompatible
    attempt on trj. On vmi1227854 job `30150186026139967`, all five failed.
    The old CLI accepted missing and wrong-schema bodies, allowed a same-time
    preview, returned 218 for a batched projection and lacked the body count.
    The recovered job confirmed test exit 101 and released the source pair.
  - [x] Read each visible body with CasStore and decode canonical FMT-BELIEF-1 Evidence.
    A repeated body still contributes each record digest. Report both counts.
  - [x] Bind prior validation to the expected head and reuse the checked event digests.
    Reject equal clocks. Reuse the shared cut across an ownership read.
  - [x] Put projection and oracle guards on every batch element. Document cut replay
    in the README and CLI contract. Leave missing owner measurement scales unset.
  - [x] Exercise old and new cuts after loss, byte changes and restoration in fresh processes.
    Inventory and compilation refused a lost observation, then reproduced the original results.
  - [x] Check malformed evidence, guard codes, unchanged files on refusal and dry-run identities.
    A valid but non-Evidence object passed journal verification and failed cut construction.
  - [x] Run all CLI targets on vmi1152480. Job `30150186026139970` recovered at exit 0,
    with terminal acknowledgement and source release. All 113 passed, including 36 forest
    tests and both stand example tests. Neither recovered job supplied a per-file receipt.
  - [x] Verify the BLAKE3 name of the [retained output](../docs/delivery/artifacts/b741c1c8150788971f4d00395c450cedca7428e18d72704c8b4010a07b0c653a)
    and close .14. Check the three working source hashes against the commit.
  - [x] Verify the exported tracker after closure. B3 has zero problems across 690 issues.
    There are 72 closed, 614 open, three in progress, one blocked, no cycles and no ready issues.
    The 18 static checks including artifact and close-reason checks run against the closure commit.

## Connect the geometry lift to verification on 2026-12-12

- [x] Recheck both queues and review BD-021, BD-115, BD-444 and the R6 hold.
  No unclaimed issue was ready. Keep the existing dependencies and owner decisions.
- [x] **ff-bd-444-yi2p** Complete the independently verifiable L-05 work.
  - [x] Rerun the pinned source replay on `f70f8e5`. RCH job `30150148814274588`
    recovered with exit 0, terminal acknowledgement and source release. Both files
    replayed, the golden matched and the generator digest agreed.
  - [x] Reproduce the missing count on the original code. Bind six 10,000-case
    predicates and nine fixtures to the measurement. Reject short counts.
    The first focused run passed 116 tests after the original failed 1 of 8.
  - [x] Compare 4,096 orientations to integer determinants, including 512 exact
    degeneracies. Reverse the first pair, translate all points, and exercise
    nonzero rounding tails through L-02. All 19 geometry tests passed.
  - [x] Find why four M0 goldens could not compile in a new gate checkout.
    Move the six export comparisons out of the library test binary. Keep the
    actual published bytes and hashes. All 667 library and 2 export tests passed.
  - [x] Confirm the older record still verifies after appending the M1 slot.
    All 22 M0 rehearsal steps passed, including registration refusals and pin failure.
  - [x] In `e21d697`, require each earlier row at M1. Refuse a milestone mismatch
    in either direction. All 70 results passed and the export bound 62 inputs.
    The second record failed on L-01 generator drift with L-05 still passing.
  - [x] Plant separate one-byte edits to expansion and predicates. All 12 controls
    refused 519 with exit 8. All retained log hashes matched.
  - [x] Check the degenerate signs, prefix rewrites, six generators, origin paths
    and ingest dependency count. Fixture job `30150186026139733` recovered at
    exit 0. The launcher reported changed source files, so repeat on stable inputs.
  - [x] Run `bash e2e/wp14_lift_l05.sh` at `05c2351`. Job `30150186026139752`
    exited 0. All 15 JSON lines passed, including both record verdicts.
  - [x] Retain [the results](../docs/delivery/artifacts/3f22bf1b1205ea548297241dc652489e90a02316d23abc7e9880a78eeb24fb57)
    with the issue. The static suite passed all 18 checks with 1,114 tracked
    inputs present. The 1,153 xtask tests passed on job `30150186026139744`.
- [ ] **ff-bd-444-yi2p remains in progress.** After M1 activation, register and
  commit the live M1 repo slot, record the seven lifts on a registered host,
  verify the export and use its id for closure. The rehearsal has no gate credit.

## Keep units through stand settlement on 2026-12-12

- [x] **ff-wp-05-5uf.13** Repair the raw public float exposed by stand pricing in `05c2351`.
  - [x] Trace the check-claims failure at `units/application.rs:649` to the
    one external consumer of `exact_binary64`. Leave the registry alone.
  - [x] Keep the signed conversion private to measurement and card evaluation.
    Use `RemovalsFt3Ac` and the existing growth arithmetic for settlement.
  - [x] Test nonfinite and negative inputs, negative zero, exact binary64 0.1,
    overflow across fragments and both neighbors of a half-cent tie. Independent
    rational arithmetic confirmed the rounded cent sequence 0, 0, 1.
  - [x] Run all 9 settlement tests, 31 forest CLI tests and 2 stand example tests.
    RCH job `30150186026139749` recovered at exit 0. All 1,153 xtask tests passed,
    including claims, re-pin fixtures and both new controls.
  - [x] Retain [the output and source hashes](../docs/delivery/artifacts/61c8f875d1fbdca9fdd584a3da11600ab3cdac70ec9ed644271facf9cc980059)
    and close the issue. All 18 static checks passed on the product revision.
    The exported graph has 689 issues, zero B3 problems and no cycles or ready work.
  - [x] Run the broader market suite. Job `30150186026139769` matched all five
    source hashes. 100 library tests and the same 9 settlement tests passed.
    The M1 legal gate was ignored.
  - [x] Fix the missing declaration caught by `check-artifacts` after closure.
    The saved stand comparison consumes `FMT-REGIME-1` through `bin:fforest`,
    as in .11. Confirm only labels and the update time changed on .13.

## Find the price that changes the stand comparison on 2026-12-12

- [x] **ff-wp-05-5uf.12** Compare all cent quotes in a stated interval on one Sim draw.
  - [x] Verify the closing tracker at `7eb0a4c`. Job `30150148814274562` passed all
    18 checks. The worker confirmed all 15 source hashes and released the job.
  - [x] Check both queues and link to .11. B3 passed on 688 issues.
  - [x] Independently compute 7,501 ChipNSaw comparisons from the saved removals,
    rotation events and terms with exact fractions and half-even rounding. The
    thinned arm leads by 10 cents at 6705 cents/CCF and trails by 5 at 6706.
  - [x] Bound the two PVs separately. Subdivide uncertain intervals and merge only
    adjacent equal orderings. Check ties, a hidden reversal and exhaustion.
    Job `30150148814274564` passed 8/8 focused tests after same-job recovery.
  - [x] Connect the market calculation to the saved example in `4c5ea88`. Preserve
    selection order, ledgers, validity and M1 locks. Explain the units and limits.
  - [x] Run real executable comparisons in both directions, invalid inputs and cold
    replay. Job `30150148814274568` matched all 31,503 product quotes across three
    products, the prior normalized ledger and all four input hashes. Eight refusals
    produced no output. The saved pair has 12 of 50 boundaries outside validity.
  - [x] Check market and CLI regressions and verify RCH terminal records.
    Job `30150148814274567` passed 773 tests across 41 targets and skipped three.
    Job `30150148814274575` ran those three explicitly. All passed. No gate was recorded.
  - [x] Retain the [five runs and price ranges](../docs/delivery/artifacts/55d321b97f572aba2fe0a6ce5a3392fc5057c2abdf551f181191a02fa2406d06).
    Job `30150148814274569` passed 18 checks on `aed3a2d`. Check the five closure
    hashes, the issue graph and both queues, then repeat the checks on the closing commit.

## Protect the earliest Week-1 capture on 2026-12-12

- [x] **ff-wp-03-bmd.5** Compare forecast chain replay with the Rust baseline rules.
  - [x] Prove whether an earlier human candidate can be cited as a baseline.
  - [x] Enforce the baseline or reference author shape and earlier transaction links.
  - [x] Check reused information sets against their content address and supplied receipts.
  - [x] Report incompatible questions and scoring rules and offer a refusing check.
  - [x] Test linked negatives, a valid reference and the historical PPI example.
    Preserve all frozen files. Recheck the capture handoff and bootstrap integration.
  - [x] Fixed in `760fb74`. All five invalid cases now return 218.
    [31 self-tests, 11 fixture steps and 90 Week-1 tests](../docs/delivery/artifacts/840b8e6c63157c4d741dedf8b26b44a79b6960f022b00107e89eb257218dff33) passed.
    The frozen PPI comparison remains unscorable. Strict verification returns 224.

- [x] **ff-wp-03-bmd.4** Feed verified content hashes to the bootstrap registrar.
  - [x] Reproduce the acceptance of an object in place of a digest list.
  - [x] Export the current verified content under the same shared store lock.
    Keep the mirror role check and avoid new requests, file writes and partial exports.
  - [x] Consume that list with both bootstrap commands. Refuse invalid files.
  - [x] Compare the three-source fixture with the frozen chain and archive report.
    Test a revision, a repeated body, a missing digest, changed terms and damage.
  - [x] Document the commands, repeat both suites and retain evidence of the limits.
  - [x] Landed in `2316eb3`. The [retained run](../docs/delivery/artifacts/fcbccfda071b6a5cb70a310eb13d17e129c97b7a490fc7e25284b723f591b396)
    passed 90 Week-1 tests, 29 bootstrap self-tests, 13 capture steps and 11 bootstrap
    steps. A changed source invalidated membership in both consumers. The real command
    refused the non-mirror account before I/O. No live data or forecast credit claimed.

- [x] **ff-wp-03-bmd.3** Keep the evidence that predates a revised publisher response.
  - [x] Check the pending BD-115 prerequisites and the existing fixture-only path.
  - [x] Reproduce lost observations, a missing status and two releases sharing a file name.
  - [x] Reject ambiguous manifests before requests or store writes.
  - [x] Reconcile prior receipts and ordered history before allowing a retry.
    Keep pre-history stores and interrupted writes recoverable.
  - [x] Exercise pending, revised and repeated data with a real curl and loopback HTTP.
    Check exit codes, request counts and stored bytes on refusals.
  - [x] Run the whole Week-1 suite and integration script. Retain results, recheck the
    issue graph and verify the evidence digest before closing the local repair.
  - [x] Fixed in `62e5560`. Seven assertions failed before repair. The final
    [87 unit and integration tests and 13 fixture steps](../docs/delivery/artifacts/0ec658cb697d93152dca05f05d856399d587cb2844c5d38e06cccb489bb985ff) passed.
    The digest covers order and membership. Independent timing and live BD-115 capture remain open.

## Value saved stands on 2026-12-12

- [x] Check all 683 starting issues. Both queue tools show zero actionable items.
  Trace stored unpriced events and dated valuation. Preserve the M1 comparison lock.
- [x] **ff-wp-05-5uf.11** Replay explicit owner cash scenarios on two saved Sim columns.
  Source and tests landed locally in `9709604`. Price examples are in `760fb74`.
  - [x] Surface the compiler's original events, validity and prescription in the
    digest-checked explanation. Preserve old column bytes and protect world selection.
  - [x] Bind both prescriptions to one opening, cut, realization and horizon.
    Check quantity units, event dates and every product's removal totals.
  - [x] Price each dated product once, round payments half-even and charge each
    thinning, planting and regeneration obligation. Refuse unsupported activities.
  - [x] Require explicit carry and arm-specific terminal values. Expand included
    carry at anniversaries. Use per-acre DCF with the declared rate and one draw.
  - [x] Connect the existing forest_stand example to the checked saved results.
    Document the terms and distinguish assumed scenarios from field recommendations.
  - [x] Run the existing dated DCF suite. RCH job `30149093326062439` passed 21/21.
    The four core and market source hashes match. Terminal acknowledged and tree retired.
  - [x] Check both digests and 636 volume entries on four saved columns from the
    2-year and 49-year examples. Independently discount the 57 and 55 payments and
    residuals in the longer pair using rational arithmetic. The expected signed
    difference at 5% is +33,359 cents/ac, changing to −80,071 at $120/CCF for ChipNSaw.
    These are reference answers calculated from the physical records.
  - [x] Check both nine-heading contracts, formatting of changed example, CLI and
    test sources, sorted terms, dependency cycles and B3 on the 684-issue export.
  - [x] Run the new stand_cash tests, forest_verbs tests and forest_stand example tests.
    Exercise both horizons, swapped columns, changed terms, no writes and damaged bytes.
  - [x] Complete core, market and CLI regressions. Run all 18 static checks on the
    candidate. Job `30149093326062457` returned 1,481 passes and 14 ignored.
    Three CLI tests refused the worker filesystem with 245. All 108 CLI tests passed
    on a second host in job `30149093326062459`, including those three.
  - [x] Run six valuation cases and seven refusals on copies of the stored examples.
    Job `30149093326062447` agreed with the independent calculation. Verified the
    nine source hashes and remote completion. Both stores were unchanged.
  - [x] Restore the missing dependency on the saved rotations from .9 in `6f8f03e`.
    The artifact check then passed along with the other 17 static checks.
  - [x] Retain the [valuation and test results](../docs/delivery/artifacts/d517629528c4e98d6cf7784844aac2b4d0847b14359a6dfb3dd6fee61ef1648d)
    and verify the closure digest. Recheck the 687-issue export, B3, both queues
    and all 18 static checks on the closing commit. BD-184 and BD-186 remain open.

## Mass and carbon production on 2026-12-11

- [x] Recheck all 682 issues at `514328e`. No proven ready item. Trace the CLI's
  unconditional missing-card result and the shared growth kernel's output checks.
- [x] **ff-wp-05-5uf.10** Apply registered cards to physical production in `4862d95`.
  - [x] Show that a mass card can be mislabeled as carbon. Enforce the requested output
    unit, basis, method, product uniqueness and registration. Test both directions.
  - [x] Load content-pinned Sim cards. Check region, species, support and volume domain.
    Use the cubic foot to cubic metre ratio exactly once. Keep mass and carbon separate.
  - [x] Convert each removal at its own boundary. Sum the final stock once. Reconcile
    the six product rows and preserve the original cubic witnesses and no-card behavior.
  - [x] Exercise projection, compile, refusal before persistence and cold explanation.
    Run a reproducible example, verify both results independently and check prior IDs.
  - [x] Test the original mass-as-carbon acceptance (31.5) and the two-harvest
    nonlinear table (2 + 2 versus 3). Reject malformed, duplicate, mismatched, missing
    and stale selections. Verify failed writes leave the store unchanged.
  - [x] Check 94 values via direct decimal arithmetic from 200 cubic witnesses. Preserve
    the four historical cubic column IDs. Correct the roll-forward CCF unit comment.
  - [x] Run growth (508 passed, 4 ignored) and CLI plus example (107 passed). Verify
    same-job terminal acknowledgement and release on the recovered CLI job.
  - [x] Compare the 54 final example files with the first run byte for byte. Match all
    13 changed files to the product revision's static-check source receipt.
  - [x] Verify all 18 static checks on the product revision. Verify the BLAKE3
    [retained output](../docs/delivery/artifacts/f9461e2995148eb83e5d4b2430b29f47945f7d50b55bf351c1ec63f877338fe8),
    B3 and dependencies. The 682 original issues retain their statuses and edges.
    No ready tasks. BD-163 and BD-186 still need their wider evidence.
  - [x] Keep local main and master together. The final revision's static run includes
    this closure and its artifact. Each long run has 12 of 50 boundaries outside
    model validity. No calibration, credit, treatment ranking or release claim.

## After final harvest on 2026-12-11

- [x] Recheck the 680 issues at `8ebc45e`. No ready items. Trace the failed age trigger
  after a clearcut and the difference between declaring a method and supplying planting stock.
- [x] **ff-wp-05-5uf.8** Establish the successor stand from explicit planting instructions in `58b4fcd`.
  - [x] Reproduce the missing cohort with mixed stock and a second harvest. Cover the
    empty-stand age clock, same-boundary actions, dates and a missed leap-year deadline.
  - [x] Bind regeneration to an actual preceding cut. Preserve the day deadline, old tree
    identities, single obligation charge and original planting history. Prevent a later
    rotation or a stale treatment response from affecting the first eligible stand.
  - [x] Verify age-one stock, the following growth step, terminal volume and two harvests.
    Both new cases failed at baseline. All 662 market tests passed on trj, including legality.
- [x] **ff-wp-05-5uf.9** Reopen both alternatives across two final harvests in `4566484`.
  - [x] Retain the actual cut receipts for downstream users. Check opening and removal
    identities, dates and densities against the next generation with no second debit.
    Woodflow consumed both receipts from a separate Sim case. The slab digest stayed fixed.
  - [x] Save measured cut and establishment details. Compare projection, compilation
    and cold explanation. Refuse late planting before the store changes.
  - [x] Add a two-rotation mode to the paired example. Run it against a new directory,
    check the supplied survival and volume arithmetic, and refuse directory reuse.
    The reader ran 22 projections at 11 horizons and reopened five columns after a change
    to the input. Report the 12/50 out-of-range boundaries in each longer simulation.
  - [x] Keep two-year IDs and older explanations stable. Run the CLI and market suites.
    On trj three CLI tests hit storage refusal 245. All 106 passed on ts1, including the
    three storage cases. Same-job recovery confirmed both terminal exits and releases.
- [x] Verify the graph, [retained results](../docs/delivery/artifacts/c4e671b38ee81f6168196572bfcd695d041d2041f75300e8586285d2ef974aa2),
  structural checks and local branch mirror. The product revision passed all 18 static
  checks. B3 found no errors across 682 issues. Both new closures share the verified
  output. Prior dependencies and closure states are unchanged. The queue is empty.
  BD-181 and BD-186 retain their wider requirements. Natural regeneration, admitted
  conversion cards, pricing, calibration and qualified forest decisions are still open.

## Stand accounting and alternatives on 2026-12-11

- [x] Check the queue at `423ca2e`. No ready work. The existing example has 2% five-year
  mortality and reports zero loss. The compiler splits the net balance by sign.
- [x] **ff-wp-05-5uf.5** Measure the physical flows in `e52c986`.
  - [x] Reproduce the missing mortality and late establishment on the original compiler.
    Two of 18 compiler tests failed. Add three simultaneous diameter crossings and a
    many-to-one transfer. Keep net production separate from changes in product mix.
  - [x] Use the residual trees after harvest. Separate projected gross growth, mortality
    at grown size, paired transfers and signed storage adjustments.
  - [x] Commit establishment at age one before recording the closing volume. Check the
    last balance against both species in the terminal slab.
  - [x] Check the unchanged 701 guard, neutralized mortality, harvest, exact transfer
    pairing, projection and cold explanation. First pass had 144 market and 104 CLI tests.
  - [x] Check complete mortality, sub-storage losses and invalid probabilities. Run 657/657
    market library and integration tests including ignored cases after two admission refusals.
    Run 104/104 CLI tests and the new example test. Recover the same ts1 job to exit 0.
- [x] **ff-wp-05-5uf.6** Compare thinning with leaving the same stand unthinned for two years
  in `3109253`. [Reproduce both columns](../README.md#project-a-stand-and-replay-a-thinning).
  - [x] Reuse one cut, stand, horizon and realization. Check both legal specifications,
    project, save and reopen each. Show the change in standing and removed volume.
  - [x] Use K1 arm_production. Independently sum the six products and check that mismatched
    units, opening identities and horizons fail. Mark missing mass and carbon conversions.
  - [x] Check the 15-file store, both column IDs and refusal to overwrite any file.
  - [x] Reopen both arms and the earlier column. Independently reconstruct the first year
    from the diameter, height, survival, treatment and packing equations. Run both arms
    for 1, 2, 15 and 18 years and compare all six balances, including final harvest.
    Change DBH in the disposable copy and confirm all three saved results are unchanged.
    Regenerate alone does not supply a new planting cohort. The 18-year case checks the
    bookkeeping of a zero terminal stand and cannot establish a second rotation.
- [x] **ff-wp-05-5uf.7** Reduce the two all-pairs scans at thinning admission in `ddfb7d8`.
  - [x] Sort diameter indices once. Keep equal diameters together and ignore zero-density
    records. Preserve record order for total basal area and the count of live trees.
  - [x] Compare support decisions against direct sums for 128 mixed stands in both
    directions, identical inputs, ties, empty stands and zero density. Test the original
    arithmetic at 384 near-integer differences where rounding might change a decision.
  - [x] Repeat all 658 market library and integration tests and 105 CLI and example tests.
    Confirm the two saved column IDs stayed identical. Recover terminal ACK and release on ts1.
  - [x] Measure the same pre/post densities on trj. The median at 10,000 records fell from
    360.816 ms to 0.479 ms. This is the isolated calculation. A near-integer difference
    can still trigger the original quadratic path.
- [x] Pass all 18 structural checks before closure. [Retain the runs and probe](../docs/delivery/artifacts/f6fb3f6386ca6661d12a9530ae72f3ab018efbf223c26fc3291987ee2be8fa10).
  Close only the three new follow-ups. Preserve all 677 earlier statuses and dependencies,
  and add progress comments to BD-181 and BD-186. Verify the B3 graph, zero active cycles
  and zero ready tasks. The 680 issues include 62 closed, 614 open, three in progress and
  one blocked. Keep the original project acceptance requirements below.

## Forest commands on 2026-12-11

The nine M0 forest commands landed in `f1b55cc`. They use supplied synthetic inputs. This is a
single-stand physical run. The longer [delivery review](#delivery-review-2026-12-11) is a dated
baseline. The cash example and the stand example have separate inputs and no shared decision receipt.

- [x] **ff-wp-05-5uf.1** Finish the pending adapter and check discovery.
  - [x] Save all 22 initial files. Resolve the original 17 build diagnostics, then repair test fixtures.
  - [x] Verify anchor tuples, CAS fit receipts, supersession, capacity arithmetic, calibration and
    holdout controls. Keep the thin without establishment as refusal 140 and test the legal sequence.
  - [x] Exercise world mismatch, locked names, malformed sealed flags and digests, fit round trips,
    4,097-option refusal and the freeze before search holdout. Verify 10/10 inventory script tests.
  - [x] Check all 71 rows and generator tests. Run 181/181 help and negative cases against the
    executable. Discovery lists 57 public leaves, with two missing M0 adapters and 12 higher locks.
  - [x] Repair the reference to a future command that broke 17 contract tests. Repeat 668/668 core,
    1,147/1,147 xtask library tests, and 1/1 verb integration test. The 143/143 market run included
    the normally ignored 60-case legality check, known answers, search and physical rotations.
    [Dispatch and dependency results](../docs/delivery/artifacts/0a5d925a8e0571f9bdee23eea17c0caf078ea46ce1a15b06d3440e44b20aa786).
- [x] **ff-wp-05-5uf.2** Use the physical compiler for projection, compilation and explanation.
  - [x] Match the supplied stand or unique class to its cut, world, sealed landbase and growth boundary.
    Require tree list, rates, validity and survival. Refuse missing S2 and ambiguous class matches.
  - [x] Derive inventory density and opening volume from the same trees. Report missing stands on
    ownership reads. Verify basal area, 220 TPA and the same opening volume as the compiler.
  - [x] Retain the real event, admitted card, obligations, reads, three balances and terminal state.
    Read them in a fresh process. Only the thinning fired. First removal was 974.190304 ft³/ac.
  - [x] Check no-write preview, matching column, 10 to 11 inch change, stable cold explanation,
    missing cut, changed column and cut bytes, and refusal to overwrite conflicting saved content.
- [x] **ff-wp-05-5uf.3** Reconstruct inventory cuts from the journal.
  - [x] Bind the landbase ID and prior cut to CELL-EVID. Plan record digests and CAS roots before
    the expected-head append. Retain complete cut bytes before the journal can reference the change.
  - [x] Preview two disturbances with the same fixed test clock and head. Compare store contents,
    record identities and cut, rebuild it after restart, check two events and reject stale append.
  - [x] Retain projection and oracle rejection. Keep ESS empty until an actual posterior update exists.
  - [x] [CLI suite](../docs/delivery/artifacts/7e918d3cc45d76dc3211fb6195dd5ad7d3a5032f0467a1e11ffa1fb2d4af050f)
    passed 104/104 on ts1, including 29 forest tests. Three journal cases on trj stopped at the
    storage check. The ts1 CLI and vmi1149989 xtask runs needed same-job recovery after transfer
    differences. Both terminated with exit 0, acknowledgment and release. No check was relaxed.
- [x] **ff-wp-05-5uf.4** Provide a reusable [Sim store](../README.md#project-a-stand-and-replay-a-thinning)
  in `3eb9093`.
  - [x] Share the typed synthetic constructors and existing sealed LB1 with the process tests.
  - [x] Run cut, check, project, compile and explain. Check repeat refusal without changed bytes.
  - [x] [Reopen all eleven files](../docs/delivery/artifacts/3854efe3e62bfa46af7444787a2d2f071516edd397be6ca5f0f045bc8089c6da)
    using the standalone binary. A 10 to 11 inch change raised opening volume from 2,922.99 to
    3,536.82 ft³/ac. The earlier column was unchanged and both reads left the store intact.
- [x] Reopen all four follow-ups after the first static run passed 16/18. Two direct calls
  violated the runtime boundary and four artifact declarations were missing.
  - [x] In `1405a3c`, route wall time and test process launch through the runtime. Isolate the
    fixture clock, storage marker and principal in the child. Preserve all permission checks.
  - [x] Connect dispatch to the verb and refusal registries, evidence cuts to the CLI binary,
    projection to cuts and the example to projection. Only the four new tasks acquired edges.
  - [x] Give rustc enough trait recursion depth for the cancellation test. Pass 18/18 replication
    tests again on a second worker without the earlier compiler warning.
  - [x] [Recheck the corrected product](../docs/delivery/artifacts/bea533846f7375f53eda54ca09e06c5edb396496dffec6a20a9f5a83244cf84d)
    with 104 CLI tests, 41 runtime tests, 181 help cases, independent process readback and all
    18 static checks. Close in dependency order, dispatch, cuts, projection, then example.
- [x] Record the remaining work on BD-186. Verify the 624 plan entries, unchanged existing
  dependencies, zero active cycles and zero ready tasks. The tracker has 677 issues including
  59 closed, 614 open, three in progress and one blocked.
- [ ] **BD-186** Keep the parent work open behind BD-184, BD-299 and BD-329. Multi-realization
  updates, effective sample size, growth forecast registration, async workflows, the full §14.7
  and §15.7 end-to-end cases and independent gates still need evidence. No live campaign is qualified.

## Implementation and verification on 2026-12-11

These results update the earlier review below. The forecast controls use private fixture stores.
They establish the stored values and reader behavior. They do not qualify a live forecast campaign.

- [x] **ff-wp-08-w8c.1** Wire CLI comparators to [selection](../crates/fforest-ledger/src/forecast_registry/selection.rs) in `40309ea`.
  - [x] Check study, source, series, support, region, resolver, vintage, clock, SHA-256 and witnessed import prefix.
  - [x] Commit persistence 37, same period a year earlier 29 and a published Normal(41,3). Decode the
    journal/CAS independently and compare both IDs, the exact quantities, vintage, law and sequence increments.
  - [x] Change history and future independently. Reject mixed units, gaps, ambiguity, absent institution,
    unknown and empty comparator rosters, missing roles, missing Dirac basis and invalid auction laws.
  - [x] Reopen the task after the broader run's 224. The library had a test key in memory and the CLI
    did not. In `83bdf71`, prove the no-key refusal, add the public key on disk, then compare the original
    positive CLI and library bytes. The head stays fixed across both previews.
- [x] **ff-wp-08-w8c.2** Reconstruct input evidence on a fresh read. Verify membership, question identity,
  linked registration rows, prior imports, cut, world, signed bounds and outcome leakage.
  - [x] Compare signed empty, unknown, removed, altered, post-cut and late-import rosters. Compare ordered
    one-row pages to a full read. Unknown eligibility stays visible as 225 and corrupt membership refuses 218.
  - [x] Test the five-day auction offset, equality and one microsecond past deadline, plus missing timing.
- [x] **ff-wp-08-w8c.3** Compute prospective CAS roots without writes. Retain supplied canonical questions
  before append. Check recursive store digests on refusals, cold and warm previews, absent and malformed
  cache, conflicting metadata, concurrent readers, restart, retries and journal interruption boundaries.
- [x] **ff-wp-08-w8c.4** [55/55 process cases](../docs/delivery/artifacts/e1f7f34f8045710cf661ae91840bcf601adb3c56d76ca4a89432bb9ea90dfc5e) at `333a812`, including all 17 earlier actions.
  [66/66 registry tests](../docs/delivery/artifacts/79065794f89bb012bcb9716e186d12652038b4d951b1142075b485c2ca30b630) overlap the broader suite below.
- [x] **ff-wp-09-zki.1** Generate registry kind labels and file and CAS warnings in `333a812`. Check four
  regenerated files byte for byte, three generator tests and 50/50 registry rows. The concurrent forest
  generator also matched all four files over 71 rows. Its untracked adapter still failed compilation.
- [x] **ff-wp-09-zki.2** [153/153 discovery checks](../docs/delivery/artifacts/5d21e90fe91804feef46f13ed994c586ede5353b84ec5f1f46b424869a58e6f9) including both help flags on 48
  leaves, 24 groups and root, six negative controls and an unknown command. Require a clean stderr on
  success, no principal, invalid inherited world and no store creation. Only the committed surface passed.
- [x] **Locked regression run** at `83bdf71`, [413/413 passed](../docs/delivery/artifacts/454c0eab3fc6142f2357d6651d23690272e18910c4a2316fa3296f39fe696e1a) across CLI library (53),
  M0 adapters (7), read surface (15) and ledger library (338). No skips. The receipt includes the earlier
  failure. This was a solo rerun. It does not establish full workspace or independent qualification.
- [ ] **ff-wp-00-a5b.1** Record owner disposition for both named refs or bundles in the
  [existing queue](beads/B3_OWNER_QUEUE.md). Both pins are present in local tracking branches.
  - [x] Recheck original comparison heads, trees, workspace members, 15 lift blobs, seed differences,
    changed files, tags and storage sizes. The earlier 0.059 GiB FA measurement is now 0.062 GiB.
  - [x] Run the original verifier on an isolated export with all nine R5 sibling paths present.
    It returned 8 only on the R6 branch assertions. Commit and tree identity passed. No pins changed.
- [ ] **ff-wp-00-a5b.2** Keep open behind the owner decision. [Reproduction evidence](../docs/delivery/artifacts/ca7c93df2dc28a07261f5118cec51f2bb979feeb53740c3da6a88ae1592e3b6f).
  - [x] Run 9/9 controls from `7e18dbd`, including both skipped observations for a missing sibling.
  - [x] Compare 624 exported rows before and after, byte for byte. Preserve the eight authorized
    dependency removals and distinguish the two ancestry and three citation candidates from R6.
  - [ ] After the disposition, verify the resulting historical and present-day observations again.
- [x] **BD-186 build and simulation subset** See the [forest command work](#forest-commands-on-2026-12-11)
  above. The full Bead remains open.
- [ ] **BD-289, BD-301 and WP-08 follow-ups** Verify issued clocks, principals, publisher authority and
  actual scoring before qualification. No historical ledger was rewritten or remote data admitted.

Before the forest work the tracker contained 673 issues, 55 closed, 614 open, three in progress and one blocked.
There were zero ready tasks after this pass. Keep BD-021, BD-115 and BD-444 with their existing owners.
See the [execution order](#execution-order-and-stopping-conditions) for the remaining work.

## Delivery review 2026-12-11

See the [follow-up review](#delivery-review-supplement) for the full command
and milestone rosters, the 21 work packages and subsequent repairs. Counts below are dated snapshots.

**The smallest useful demonstration is a cash reconciliation. The smallest promised decision is still missing.**
On main `948d04d4203f420a5b06f06d667c6dbf53fc5e12`, a developer can reproduce one synthetic
thinning, follow the wood into a sale and trace the money. A fresh researcher cannot yet submit a thinning
policy on Analog-SabinePine-01 and get a sealed, defensible comparison to the strongest baseline.
A steward cannot start that run from an approved corpus in this checkout. None of the four §3 journeys
has end-to-end acceptance evidence here. The next demonstration should join those pieces on one frozen
stand set, including a refusal when evidence is missing.

Scope is the committed tree above. The live checkout also contained concurrent changes to the CLI, core,
generator and registries. Counts and remote runs here exclude those changes. No installed `fforest` on PATH,
local release tag or local `refs/notes/fforest-ci` established a shipped or qualified revision. External
installations and hosted releases were not audited. The [plan](../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md)
§0.4 requires landed code, a contract, tests and known answers, a gate record, reachable verbs, provenance
and agent use from robot-docs. The engineering log below records work at earlier revisions.

### What an operator can reproduce

- **Working synthetic example.** `cargo run -j 2 --locked -p fforest-gym --example episode_cash`
  completed on ovh-a via RCH, job `30149093326061596`. Removing 80 trees/acre on 20 acres produced a
  1,600-tonne sale for $160,000 paid on day 61. At zero discount, $7,000 of action costs and $700 of
  carry leave $152,300 versus −$700 for holding. The $153,000 difference excludes 376.2 trees/acre
  and an unsold lot. The result is `PartialValue` and `Inconclusive` on one cluster. Keeping those
  qualifications is a success. Ranking policies from this difference would be an error.
  [Example](../crates/fforest-gym/examples/episode_cash.rs) report digest
  `73f34dcfb3c07fab78330e10854ad84d43bb662f7fbd25038431dbaa096a23b3`.
- **Working offline capture checks.** `python3 -I -m unittest discover -s tools/week1` passed 80/80.
  `bash e2e/data_week1_capture.sh` passed 13/13 and `bash e2e/data_bootchain.sh` passed 11/11 in a
  private source export. These exercise custody, changed terms, redirects, chain gaps and tampering.
  No publisher fetch, real daily witness or independent signature was established.
- **CLI smoke.** `cargo run -j 2 --locked -p fforest-cli --bin fforest -- --help` exited 0 remotely.
  Registry, placement and generated handler names agree on 48 dispatched out of 50 M0 names.
  Claim 6, data 12, forecast 4, ledger 10, substrate 9 and units 7. Two substrate names remain locked.
  Root help calls the surface read-only despite 2 prepare, 5 admin and 3 commit leaves. The other
  38 are 37 read and 1 explain. This is a static dispatch count and one invocation.
- **Ingest.** RCH job `30149093326061629` on ovh-a passed 440, failed 0, ignored 1 across the
  two-crate ingest workspace with `--lib --tests`. The held-out data access test requires a second OS user.
- **Main Rust workspace, excluding xtask.** RCH job `30149093326061601` on trj returned 101.
  Across 124 test summaries, 3,640 passed, 98 failed and 51 were ignored. The five failing targets
  were Claim library (1), CLI m0_verbs (1), ledger library (86), ledger labruntime_protocol (9)
  and runtime sealer (1). Of those failures, 96 reported storage admission errors. The sealer
  test failed binding a Unix socket. It never exercised the blocking-stream assertion.
  The remaining Claim test expected a configuration error for code 130 even though core now admits it. Compare
  [the expectation](../crates/fforest-claim/src/claim/conservation/tests.rs#L290) with
  [owner validation](../crates/fforest-core/src/refusal/conservation.rs#L209) and the builder catalogue.
  Exercise balanced and over-tolerance inputs under the intended owner before changing that expectation.
- **Cross-host check.** `forecast_m0_adapters_call_verbs` stopped in setup with 245 `LedgerUnwritable`
  on trj. On ovh-a, job `30149093326061638` passed CLI m0_verbs 7/7, CLI library 50/50 and ledger
  library 337/337. The parity test uses the same constant and empty input maps on both sides of its
  comparison. Passing it still leaves the forecast risks below.
- **Crash recovery.** On ovh-a, job `30149093326061644` passed ledger labruntime_protocol 10/10
  including seeds 0–999, and runtime labruntime_protocol 5/5. Thus all 96 storage failures passed
  on the second worker. The same socket bind still failed (sealer 6/7). The listener maps any bind
  error to 245, so the message alone cannot diagnose a filesystem admission failure. The
  [test](../crates/fforest-runtime/tests/sealer.rs#L272) skips the short-path helper used at line 158.

RCH reported differences under `target/` after these three main-workspace runs. Same-ID recovery
confirmed exits 101, 0 and 101 respectively, terminal acknowledgments and release of all three source
trees. The narrower retries do not replace the failed workspace run.

**Socket control.** Back on trj, job `30149093326061673` ran `-p fforest-runtime --test sealer` with
`--config 'target.x86_64-unknown-linux-gnu.runner=["env","TMPDIR=/tmp"]'`. All 7/7 passed on the
unchanged revision. This implicates the temporary path. The underlying OS error was discarded.
For BD-072 use the existing short private directory helper and test with a long TMPDIR. In total,
97 of the original 98 failures passed in focused reruns under different conditions. The Claim
assertion was unresolved on this revision. Both test fixes are covered in the follow-up.

For the main run, RCH executed the following on the pinned clean base. For ingest use
`--manifest-path ingest/Cargo.toml` in place of `--exclude xtask`. Test debug info and incremental
compilation were disabled after a worker disk limit. No tests or gate thresholds were changed.

```sh
cargo test -j 2 --locked --config profile.test.debug=0 --config profile.test.incremental=false \
  --workspace --exclude xtask --lib --tests --no-fail-fast
```

### Vision checklist and missing proofs

| # | Plan goal or journey | Current evidence | What would change the assessment |
|---|---|---|---|
| 1 | G1 traceable value chain, §§7–13 | Partial. Exact core units, money, temporal cuts, Claim support and conservation, CAS and journal recovery exist. | WP-01/02. Clear conservation and ledger failures, replay an anchored claim from stored inputs, reject a late witness, verify claims, units, time, ledger and anchor records. |
| 2 | G1 biological state, §§14–16, BET-5 | Partial. [Growth fitting](../crates/fforest-growth/src/fit) and inventory roll-forward and SBC provide estimators and synthetic recovery. No admitted stand set with held-out Gulf South performance. | WP-04/05. Freeze a landbase, reproduce the oracle or record the specified kill decision, run recovery, SBC, time-split holdout, skill vs null and reconciliation. BD-156/162/168/173–177. |
| 3 | G1 harvest to owner cash, §§15–25 | Partial. [Market](../crates/fforest-market/src) has regime compilation, search, bucking, custody, haul, clearing and valuation. Supplied prices, demand and terminal assumptions still determine what the cash comparison means. | WP-06/10. Join three products and three contract forms to 3–5 competing mills. Reconcile quantities and payments, require comparable terminal rights, and plant infeasible haul and legal cases before BD-347. |
| 4 | G2 adversarial confirmation, journey B, BET-1/2 | Partial. [Arena admission](../crates/fforest-gym/src/arena/protocol.rs#L937) spends alpha and executes a toy world. [BL-6](../crates/fforest-gym/src/baselines/mod.rs) optimizes supplied micro-baskets. Neither proves a forest campaign. | WP-02/07/10. Separate sealer identity, real forest runner, BL-0…7, paired receipts, restart and leakage tests. Require §27 known answers, all reachable exploits refused 20/20, positive control promoted ≥13/20, and the prespecified family test. BD-087/245/338/347/349. |
| 5 | G3 fresh-agent use, §29, BET-3 | Partial. Generated CLI and inspection work. A researcher lacks the full gym workflow and independent robot-docs trial. | WP-09. Fix help at its generator, test actual stdout, enforce role and world boundaries, then run envelope, parity and fresh-agent tasks on the wedge. BD-301/313/314/321/329/346. |
| 6 | G4 authority, journeys A/C | Partial types. [Core authorization](../crates/fforest-core/src/authz) and command checks do not establish isolated human ratification, plan ceilings or crash-safe effects. | WP-12. Show OS denial to the agent, signed principal ratification, refusal 310 on a changed plan, single-effect recovery and prevention of Real use of simulated receipts. BD-410/411/731/419. No Real mandate through M4. |
| 7 | G5 public data, journey D, BET-5 | Partial. Capture tools, ingest workspace, [manifest loading](../crates/fforest-landbase/src/manifest/loader.rs) and CLI exist. No active source, resolver or Week-1 mirror rows or reviewed selection in the snapshot. | WP-03/04/19. Authorize inputs, verify custody and licence, demonstrate unprivileged promotion refusal 330, authorized exchange and LDAF calibration refusal 181. Test wedge sufficiency before expanding geography. BD-114/115/331/620/623. |
| 8 | Honest forecasts, §§10, 35, BET-4 | Partial. [Scoring and monitors](../crates/fforest-verify/src) and [forecast storage](../crates/fforest-ledger/src/forecast_registry) exist. The CLI evidence gaps below prevent trusting a prospective comparison. | WP-08/13. Witness before publication, reproduce exact baseline and eligibility after restart, count voids and missing outcomes, demonstrate the named lane's sample size and crossing. BD-116/289/291/345/436/437. |
| 9 | G6 upstream wood properties, BET-7 | Partial. WP-14 has six closed seed tasks. No M0 card run or demonstrated end-to-end consumption of the upstream wood pack. | BD-448–453. Check oracle data and conversion through products, track upstream acceptance, exercise KILL-SUB-CARDS if its clock expires. |
| 10 | Owner decision and flagship value, §§5, 40, BET-6/8 | Unproven. No accepted public-stand owner card or operating cost comparison. FS-1 at scale, western/BC biology, spatial carbon and company accounting are beyond the demonstrated path. | WP-18/19 then WP-11–13/15–17. For BD-600–605 independently recompute owner net on ≥3 public FIA stands and record acceptance or rejection with reasons under UnqualifiedResearch. Require eight positive bounds at BD-263 and matched Shadow costs at BD-418. Keep WP-20 programs labelled and separate. |

### Why the current graph cannot establish delivery

At the reviewed revision there were 652 issues. Of 631 tasks, 624 have plan IDs, three extend the plan
and four were ad hoc. 39 were closed (29 in WP-00, six in WP-14 and four ad hoc), 610 issues were open
including 21 epics, and three tasks were in progress. 119 unfinished tasks had comments. The 33 output
closures and six gate closures account for all 39. All 56 retained artifact names matched their BLAKE3
bytes. This is a check of retention, independent of whether an experiment met its intended purpose.

The 2,275 blocking edges were acyclic. `br ready` returned no unclaimed tasks. The 24 items counted
as actionable in `bv --robot-triage` included 21 epics and the same three active tasks. Among 592 unfinished
tasks, BD-021 was a strict ancestor of 588, BD-115 of 475 and BD-444 of 244. These sets overlap.
Dates in §40 are targets. An edge count or a low-confidence throughput forecast cannot date a live
publisher observation, an owner decision or an independent trial.

| Exit | Unfinished / all strict task ancestors before review | §40 gate entries | Decisive missing result |
|---|---:|---:|---|
| M0 BD-330 | 156 / 191 | 24 | Foundation records on admitted inputs and hosts, including wedge feasibility |
| M1 BD-349 | 315 / 350 | 39 | One reproducible sealed policy comparison and the separate owner slice |
| M2 BD-348 | 470 / 505 | 38 | FS-1 scale, value, authority and prospective campaign |
| M3 BD-499 | 537 / 572 | 18 | Western spatial and carbon evidence plus measured operating cost |
| M4 BD-529 | 591 / 626 | 12 | Company tier, FA reconciliation and live forecast disposition |

Counts exclude the exit itself. Gate names can recur across milestones. The 131 mapped entries are
distinct from the 107 definitions and 14 registered run slots across the tree. For a fresh read, run
`python3 -I planning/tools/m0_inventory.py` from the root. Check [the roster](beads/gate_beads.tsv) before
interpreting [closure](../crates/xtask/src/gates.rs#L2323), which enumerates registered non-alias
slots and can return zero exit status with open work. [The allowlist](../registries/allowlist.toml)
has M0 active with an empty implemented list.

| M0 inventory at the reviewed revision | Count | Gates, omitting the GATE- prefix |
|---|---:|---|
| Historical Pass exports on five revisions | 6 | REG-01, SCOPE-01, LAYER-01, CONTRACT-01, LIFT-01, SUB-02 |
| M0 run registered, no export | 6 | CLAIM-01, UNIT-01, TIME-01, FA-02, GROW-RECOVER-01, GROW-SBC-01 |
| Defined without M0 run | 11 | SUB-01, LEDGER-01, ANCHOR-01, SEAL-01, FCST-01, GROW-ORACLE-01, GROW-COST-01a, DATA-01, DATA-02, INT-FSQL-02, CARD-01a |
| Definition pending under §0.5 | 1 | WEDGE-01 (BD-331) |

No export names the reviewed commit. Verify each record against its scope, inputs and source, apply
the plan's reuse or rerun rules and review all 24 dispositions before BD-330. No gate was promoted here.

### Missing acceptance work and the path to a decision

All six §4 goals have plan work. The [README reference catalogue](../README.md#public-data) explicitly
leaves extensions such as PAD-US, gridMET and the BC Harvest Billing System outside the M0–M4 queue.
Keep them out of the wedge unless its scope changes. **Closing the original queue alone would leave
the outcome undetermined.** A valid kill decision can close an experiment. Several implementation details
also lacked an explicit end-to-end test in the queue. The review added ten tasks in four groups.

1. **Forecast comparators and evidence at `948d04d`, before the fixes above.**
   [Registration](../crates/fforest-cli/src/handlers/forecast.rs#L232) supplies a quantity of 1 in unit 1
   to both persistence and seasonal baselines. [The reference branch](../crates/fforest-ledger/src/forecast_registry/verbs.rs#L169)
   constructs Normal(1,1). A same-transaction pair can therefore compare to the wrong forecast.
   Carry two different observed values through a restart and verify both baseline bytes and scores.
   Bind dates and evidence from the retained cut. Due and ledger pass empty snapshot maps, while
   [eligibility](../crates/fforest-ledger/src/forecast_registry/eligibility.rs#L339) iterates only mapped inputs.
   Test missing, late and outcome-contaminated inputs and the auction date separately. This is a code-path
   risk, with no demonstrated live false verdict. Preserve the direct auction restriction and bootstrap route.
   [Baseline construction](../crates/fforest-ledger/src/forecast_registry/verbs.rs#L410) can write CAS before
   the dry-run branch and the adapter drops a question-cache save error. Compare store bytes before and
   after preview, simulate interruption, and require a recoverable committed identity.
2. **CLI help at `948d04d`, before the fixes above.** Fix the generator and regenerate. Run the binary
   at root, group and leaf level. Compare write-capable names against registry kinds and exclude locked
   commands. Keep the README examples limited to inspection.
3. **Pin evidence, `ff-wp-00-a5b.1–2`.** In a private source export with sibling repositories available,
   `planning/tools/verify_all.py` exited 8. Assembly, registers, type checks and the generated 624-task
   graph passed. The sole failing check, R6 P5, reproduced three differences in the checkout.
   Tracking branches now contain FF-SIM-00 and FF-FA-00, and the accounting checkout measured
   0.059 GiB against a dated 0.08 ±25% observation. Commit and tree IDs matched. Preserve that history,
   test repacking and moved refs, and still fail on actual object drift. A separate B3 export check
   raised two ancestry candidates (021→023, 025→003) and three citations (440→007, 446→009/270)
   on both the original and updated plan rows. Review the references before adding any dependency.
4. **Operator visibility, `ff-wp-10-o5t.1–2`, complete.** The [inventory](tools/m0_inventory.py)
   joins the roster, definitions, slots, exports and command placement without writing state.
   `python3 -I planning/tools/test_m0_inventory.py -v` passed 8/8, including the §40.2 and generated
   handler comparison, absent slots, superseded passes and duplicate records. See the retained
   [snapshot](../docs/delivery/artifacts/ab4ff882e15a1b370052c0678e67a42d6f0bd9e225c43ec95bd1351452127844)
   and [test output](../docs/delivery/artifacts/b695ddb293bedb7dd6f4685b58e14b109aa167e99f2f14b7511a627d279d70ef).

After the review the tracker held 662 issues, 618 open, three in progress and 41 closed. The normal
B3 check passed with all 624 plan IDs, zero active cycles and byte-identical plan rows in the extended
export. `br ready` returned four tasks. Start `ff-wp-08-w8c.1` and `.2` together. The help and pin
repairs can proceed independently. No original blocker was removed or milestone closed.

RCH ran the unchanged xtask on the reviewed base with the updated tracker and both retained outputs.
`check-artifacts` passed on 662 issues (55 declared, 607 undeclared open) in job `30149093326061648`.
Without Git history, `check-close-reasons` verified the 35 output closures but could not resolve the
six gate commits. Supplying the pinned HEAD history bundle on the worker verified all 41/41 in
job `30149093326061655`. All 58 artifact names matched their content. These checks validate the
recorded evidence at its own revisions. They do not rerun the underlying experiments.

### Execution order and stopping conditions

1. **Start the two M0 clocks together.** BD-021 needs dsr on a second registered comparable host and
   matching clean receipts on a candidate. The 3 December dependency exception is conditional on its
   named e2e. Keep the graph intact until the evidence exists. In parallel, for BD-115 record selection,
   mirror identity and contacts, pin terms, URLs and redirects, then capture and preserve the originals.
   Start BD-116 daily witnessing before the next eligible publication. Missed issues stay missed. Start
   the partner terms and measurement clock in parallel. BD-444 addresses M1 ingest parity independently.
2. **Try to disprove the wedge early.** At BD-114 → BD-331 test the pinned EVALID for ≥20 Texas counties
   and ≥200 eligible pairs, then the last two expected TTPT issues for ≤50% suppression. If it fails,
   record KILL-DATA-01 and the permitted geography change before fitting. Keep LDAF validation-only.
   In parallel finish the three open review groups above and the outstanding M0 records.
3. **Measure before scaling.** For BD-157 on the reference host retain record-year ≤100 ns, bucked stem
   ≤2 µs, table ≤4.68 s, record ≤32 B with separate slack and second-buffer peak, and 800 arms ≤120 s on
   36 cores. Record any overrun. Re-time production bucking at BD-886. No such performance evidence
   was established here. Do not extrapolate from the cash example or test runner timings.
4. **Require one replayable handoff.** Join the frozen oracle landbase, growth, market, custody, terminal
   value, witnessed forecasts and paired sealer on the same identities. Run the positive and negative
   controls above, reproduce a decision from robot-docs alone, and deliver the independent owner card.
   BD-345/346/347 and BD-605 feed M1. A refusal or inconclusive result must survive replay unchanged.
5. **Scale only after reviewing that outcome.** At M2 measure 475 clusters against 27.23 core-hours
   (BD-262) and all eight lower bounds against zero (BD-263). At M3 measure the matched annual Shadow
   cost ratio against 0.5 and apply the registered futility rule (BD-418). Keep M4 accounting and live
   skill conditional on their own evidence. The fallback for an unpowered lane is no skill claim.

## Delivery review supplement

On 2026-12-11 the second pass started at `72d1d53` with the same product code and 662 issues after
the first review. A live remote query found main and master at `948d04d`, zero tags and zero GitHub
releases. The runs below used binaries compiled from source on RCH workers.

### Operator checks on the pinned build

The [machine-readable evidence](../docs/delivery/artifacts/4f10b264609559fb1e59cc33a763c6840a3f98c147fa4b6cc0a20aed8f5690c3)
retains the example exits and output hashes, CLI checks, every plan task grouped by status and the
gate owner, slot and exit for each roster entry. The live tree had nine additional forest handlers
under development. This comparison excludes those changes.

RCH job `30149093326061686` on ts1 matched root and all six group lists to the generated Rust
table. Each of 48 leaves printed its own help and returned exit 2 for an unknown flag.
Seven requests returned 110/2, the two locked substrate names plus triage, robot-docs guide,
capabilities, doctor and next. Six inspection calls returned parseable JSON. Catalog, tx-east
resolvers and reference classes were empty. Units returned constants with no cards. Substrate
reported five Main foundations and M0 scope. None of this exercises a privileged success path.

| Family under crates/fforest-cli/src/handlers | Dispatched paths, grouped by receiver | Limits and next challenge |
|---|---|---|
| claim | absence, refclass list/show, show, support check/show | Try missing CAS and wrong-world evidence on a populated store. Empty list alone proves decoding. |
| data | catalog, resolver list in main. Mirror, verify, license-check, notice, quarantine, corpus build/audit, resolver snapshot via ingest. Exchange promote/withdraw have separate handlers. | Exercise bad role with a real source row. Inspect output files as well as registry kind. Require denied and authorized promotion on the same payload. |
| forecast | due, ledger, register, resolve | Reconcile actual stored inputs, witnesses, clocks and proper scores. Adapter parity can preserve the same error twice. |
| ledger | act digest/commit, anchor, bundle verify, cas get/verify, cert show, head, replay, verify | Inject loss between commit and response. Replay and exact retry must recover one identity. |
| substrate | ask list, card explain/show/verify, crate contract, drift, lift list, scope status, status | Drift record and lift verify remain locked. Check changed upstream objects and absent cards. |
| units | calendar show, cards, map, money rate show, money show, show, time show | Exercise unknown bases, missing rates, incompatible evidence and interval cut boundaries. |

RCH `30149093326061685` ran all 39 README example entry points as harness-free targets through a
temporary offline manifest with the original example sources. 38 exited zero with empty stdin.
The route probe returned 3 (`missing_step_newline`). On ovh-a `30149093326061687` reproduced that
failure, obtained e-02 → e-08 → e-05 at 6,000 mm with n1 and passed 12/12 route script cases.
This measures startup and protocol compatibility. It does not validate every printed result,
each standalone Cargo invocation, public inputs or the §27 cost model.

Several programs exercise enough logic to make a falsifiable comparison.

- The synthetic growth posterior gave the two members weights 0.880797 and 0.119203. Its own output
  labels the evidence Assumed. The forest cycle retained 20 stems per acre, then produced 18 surviving
  retained stems plus 400 new trees. Neither run estimates regional survival.
- The micro-basket solver found two feasible schedules among nine and a $2,000 assumed gain over hold.
  This supplies a small exact reference for a solver. It establishes no performance bound at 100k acres.
- The 400-pair bounded comparison cleared a $5/acre point contrast with a $2.28 lower display. Giving
  both arms $4/acre of uncertainty widened the difference to [−$3,$13] and returned Inconclusive.
  The required-condition intersection did not clear. Supplied histories already have
  [paired continuation support](../crates/fforest-gym/src/score/terminal/continued_pair/CONTRACT.md).
  Connecting those histories to the same sealed forest run is the missing demonstration.
- The scoring probe separated an unpublished result (Missing) from a withdrawal (Void). An ensemble
  CRPS of 0.5 on a supplied law cannot establish prospective skill.

An AST scan of Rust source under both workspaces found zero `todo!` or `unimplemented!` invocations.
The two grep hits for `todo!` are negative documentation examples. The oracle compiler's placeholder
area and footprint identities are replaced by the [manifest loader](../crates/fforest-landbase/src/manifest/loader.rs#L950).
The forecast dispatch path passes constant comparator inputs. A stub scan alone misses that defect.

### Performance evidence

The [optimized four-worker benchmark](../docs/delivery/artifacts/581432ca692ec0d7f1e6163ac28059f5a6486ca22c688463a7c637b6ad5835f3)
on trj recorded spawn p50/p90 of 9.883/11.933 µs and join p50/p90 of 20.280/21.801 µs with
asupersync 0.7.0. The spawn median falls inside the historical E113 range of 4.4–10.7 µs.
The [measurement loop](../crates/fforest-runtime/benches/spawn_cost.rs#L108) times each batch from
start to last exit and first entry to return. These intervals overlap. It divides each span by 100
and repeats each quotient 100 times. The reported 2,000 tasks supply 20 measured batch observations
after three warmups. Do not add the spans or interpret p90 as an individual task latency. Record
per-task endpoints for that question. BD-075 still needs its worker-count comparison. Neither the
growth cost target nor the FS-1 campaign budget can be inferred from this benchmark.

### Coverage and bridge by work package

Across §§41–42 all 624 plan IDs have their generated done-when text in the live acceptance field.
616 carry every original direct dependency. The eight exceptions have recorded 2 December owner
decisions removing BD-021 from 023–026 and 440–442 and BD-270 from 446. Preserve those decisions.
They differ from a blanket waiver of dsr. Every one of the 131 gate rows has a blocking path into
its own exit. This says where work belongs, without asserting its result.

Rows below supplement the goal table. Counts refer to original plan tasks only. C means critical to
safe interpretation or a milestone, H means major and M means minor. S is a local correction, M a
component, L a multi-component effort and XL a campaign or external dependency. Coverage answers
whether the original tasks specify the necessary evidence. “Conditional” depends on real measurements,
providers or operator decisions. “Partial” needs extra controls below. BD numbers identify what to run.

| WP · closed/plan · source | Current evidence and gap | Coverage · impact/size | Required change and decisive test |
|---|---|---|---|
| 00 · 29/31 · §§0,30–31 | Partial. xtask checks exist. Two-host CI and reproducible pin audit remain open. | Partial C/L | 021 plus dated R6 repair. Require comparable host receipts, reject changed objects and tolerate repacks. |
| 01 · 0/36 · §§7–11 | Partial. Core types and Claim arithmetic run. Owner 130 and its regression test disagree. | Partial C/M | Reconcile coverage residuals. At 053–055 replay time cuts, unit bases, unknown evidence and owner-specific errors. |
| 02 · 0/36 · §12, §27 | Partial. Ledger retries and Unix peer tests exist. Host setup can mask the assertion. | Partial C/L | Portable socket fixture, then 077–079,087. Interrupt append and anchor separately. Require replay parity and denial across OS identities. |
| 03 · 0/31 · §33, App E–F | Partial. Ingest and capture checks work offline. Selection, approved data and trustworthy filter behavior are missing. | Partial C/XL | 090/108/109–116. Refuse unknown role, show notice effects, preserve changed terms and reject tampered digests before promotion. |
| 04 · 0/25 · §§9,13 | Partial. Manifest, coverage, terrain and route engine exist. No demonstrated full compiler run on the wedge. | Partial H/L | 128/135/141. Give the probe valid input. Cross-check oracle and compiled topology, seasonal closures and support gaps. |
| 05 · 0/45 · §§14–15 | Partial. Growth fit, posterior and regeneration code exist. Regional oracle, recovery and cost remain unqualified. | Conditional C/XL | 156/157/162/168/172/183. Pin holdout clusters, reproduce roll-forward, reject illegal regimes and measure full draw cost. |
| 06 · 0/46 · §§17,19–20 | Partial. Market, contracts, woodflow and value feed episode_cash. Terminal value is excluded. | Partial C/L | 201/212/223 with WP-07. Trace sale form, price date, quantity, carry and rights through one handoff. Refuse double counting. |
| 07 · 0/41 · §27 | Partial. Arena protocol, policy and score exist. A toy world cannot qualify forest policies. | Partial C/XL | 241/245/252/262/263. Freeze BL-0…7, restart under seal, reproduce null, exploits and positive controls, then apply family rule. |
| 08 · 0/34 · §§10,35 | Partial. Scores and eligibility exist. Adapter evidence and authority are incomplete. | Partial C/L | 278/286/289/291. Vary clock, principal, vintages and outcomes independently. Verify immutable paired forecasts and witnessed order. |
| 09 · 0/22 · §29 | Partial. Generated dispatch works. Help misstates writes and lacks the planned agent journey. | Partial H/L | 301/305/313/314/321/329. Challenge role, world, envelope, help and parity. Independent agent must finish with robot-docs only. |
| 10 · 0/20 · §§3,5,40 | Unproven. No qualifying Analog-SabinePine-01 receipt. | Partial C/XL | 331 before fitting, then 335/338/340/345–347 → 349. Reuse exact frozen identities and test a different future behind the same cut. |
| 11 · 0/47 · §§16,18,21,23 | Not started as an integrated FS-1 run. No certified 100k-acre chain. | Conditional C/XL | 360/363/369 check schedule bounds independently. 375–379 reconcile mill inputs and kiln fallback. 383–389 perturb tails, dependence and binding obligations before scale. |
| 12 · 0/33 · §§24,28 | Partial. Core authz exists. Ratification, field effects and annual Shadow comparison remain unproven. | Conditional C/XL | 398/406/410/411/419. Change signed plan, deny reuse, crash before and after effect. Recover once. At 418 price 12 matched weeks including owner time. |
| 13 · 0/19 · §§10,33 | Not started as a witnessed campaign. Resolver registry is empty. | Conditional C/XL | 420/424/428/432/436–437. Separate auction, index and validation lanes. Log every missed issue, void, censoring and prespecified crossing. |
| 14 · 6/36 · §32 | Partial. Six lifts or foundations closed. Card lookup alone establishes no upstream adoption. | Conditional H/L | 448–453 then 458/467. Reproduce material oracle and moisture-axis migration through a product or record the named fallback. |
| 15 · 0/35 · §§13,22–24 | Not started as FS-2. Local routing is insufficient for spatial, carbon and field claims. | Conditional C/XL | 470/473/482–486/490–498 with WP-17. Reconcile stocks and reversals, deny missing consent, replay offline field conflicts and requalify sealer. |
| 16 · 0/34 · §§25–26,34 | Partial boundary only. No demonstrated company close. | Conditional H/XL | 500 isolates FA first. 507–508/513/517/522–524 reconcile bridge, books, nine QoE checks, covenants and capital. Check absorbed DEC-04 once. |
| 17 · 0/15 · §§14–15 | Not started as a qualified western or BC model. Southern fit cannot establish transfer. | Conditional H/XL | 670/673/676/679/681–682/689. Pin regional crosswalk, replay western oracles and hold out OR/WA and BC separately before WP-15 use. |
| 18 · 0/13 · §§5,40 | Unproven. No owner acceptance or comprehension evidence. | Conditional C/L | 602–605. Independently reconcile ≥3 FIA stands and capture refusal as well as acceptance. 606–611 compare brief and workbench and repeat by tier. |
| 19 · 0/7 · §40.8 | Not started on admitted partners and measurements in this checkout. | Conditional C/XL | 620–623/634. Verify signed scope and measurement cards. Reject expired rights and record the agreement clock independently of engineering progress. |
| 20 · 0/18 · §5.3 | Unproven. No registered A–J expansion result. | Yes for experiments H/XL | 635–647 and dependent work. Preserve separate hypotheses, prerequisites, first falsifiers and exits. An experiment cannot advance a flagship by association. |

**Missing specific acceptance cases.** No uncovered top-level §4 goal surfaced. BD-108 specifies filters
and BD-128 already owns route behavior. Neither ensures a typo refuses on an empty catalogue or that
the README pipeline supplies the route protocol. Likewise the socket path, new 130 owner, notice side
effects, forecast environment overrides and the paired replay across WP boundaries need explicit checks.
These are narrower than missing entire subsystems. Repair the local failures now and retain the longer
experiments under their existing owners.

### Can a forecast earn credit?

**Authority at the cut.** [The adapter](../crates/fforest-cli/src/handlers/forecast.rs#L94) can label
an environment timestamp as Mirror with no receipt. It accepts principal strings including baseline
and reference, and can synthesize a digest for an empty information set. The
[registry](../crates/fforest-ledger/src/forecast_registry/mod.rs#L185) initializes a fixed clock and
compares its supplied bounds at registration. These are useful fixture seams. They cannot independently
establish a caller, a date or complete knowledge. This is source evidence of a trust gap, with no
observed successful live misclassification.

Keep deterministic fixtures reproducible. For prospective credit bind admitted ledger bounds,
permitted author, procedure and retained input manifest to the same registration. Keep the external
witness independent. Test the same bytes with an expired cut, overlapping bounds, changed principal,
changed procedure and omitted manifest. A later witness must never repair a missing contemporaneous
record. Verify exact sessions and segment identity after restart. Preserve bootstrap evidence at its
own ceiling. Keep BD-065/280/282 and BD-289/291 separate from the bounded CLI repair.

### What must survive a restart?

A joined evidence trail matters more than another independent green test. In BD-347 fork a sealed
fixture at one decision cut. Hold stand, admitted history, policy, task, procedure, price vintage
and random stream coordinates fixed. Change a future price and a future inventory observation.
Compare the information actually available and action bytes before reveal, then confirm that at
least one realized outcome changes. Match invariant fields only. The sealed future commitment and
full receipts can legitimately differ. Do this in a separate test campaign so it consumes no live
attempt. A second run must replay the same branch, including any refusal, without new spend.

Exercise the handoffs independently. At ingest, distinguish local notice files and the optional CAS
result from approved exchange bytes. At registration, require the exact forecast and baseline set
after interruption. At confirmation, compare slot, index, spend and job identity across retry. At
presentation, require the owner view to retain exclusions and the research ceiling. Log input IDs,
branch, expected and observed values, exit, duration, peak memory and verdict. Keep withheld truth out
of the pre-close trace. On disagreement stop at the first mismatched boundary and preserve both traces.

| Exit | Unfinished / strict ancestors at 72d1d53 | Roster rows / exact definitions / registered slots / exports | Names missing an exact definition, without GATE- |
|---|---:|---:|---|
| M0 | 162/197 | 24 / 23 / 12 / 6 | WEDGE-01 |
| M1 | 321/356 | 39 / 33 / 2 / 0 | CLAIM-02, SUP-01, REG-KA-01, GYM-RESTORE-01*, GYM-NULL-01*, AGENT-01 |
| M2 | 476/511 | 38 / 35 / 0 / 0 | SCHED-CHECK-01, SCHED-SOLVE-01, FIELD-04* |
| M3 | 543/578 | 18 / 14 / 0 / 0 | AGENT-01, FIELD-01, FIELD-02, FIELD-03 |
| M4 | 597/632 | 12 / 12 / 0 / 0 | None. DEC-04 aliases ACCT-02. |

The roster has 116 distinct names. The three starred aliases already map to CAL-01, CAL-02 and
EFFECT-01 respectively. Count one record per owner. The only M1 slots are GROW-ROLL-01 and
REG-LEGAL-01. The four definitions outside the mandatory roster are WOOD-03/04/05 and FSIM-01.
Check their conditional triggers separately. Add pending definitions with their implementations
under §0.5. A missing slot is work to do, never an automatic pass or an observed product failure.

### Can the cash comparison reverse?

At zero discount the example identifies a $153,000 cash advantage. Define D as the difference
(thin less hold) between the two **net** continuation values, including handoff liabilities exactly
once. For this example the whole comparison is $153,000 + D. A $153,000 deficit erases the gain.
A larger deficit reverses it. The fixture gives no defensible bound on D. Treat this as a falsifier,
never as a timber appraisal. If the independently supported net tails are [a,b] and [c,d], the
conservative difference lies in [a−d,b−c]. Pair within a world first when joint data exist. Do not
substitute a marginal interval for a confidence bound on the campaign mean.

At BD-347 reconstruct every handoff from dated cash, outstanding rights, remaining inventory and one
feasible successor for the entire ownership at the same action-independent reference price. Test
duplicate rights (185), omitted carry (147), a partial total (190) and a shared capacity constraint
that makes the individually best stand actions infeasible together. Require the same abstention
after restart. A missing continuation stays unknown.

At BD-263 on the separate FS-1 ledger, freeze θ, paired clusters, 30 years, 5% real, the strong
slate and the NearRandomWalk stress before sampling. For J=8 use αᵢ = α/[i(i+1)], lower error αᵢ,
upper error αᵢ/J and lower-leg β = (0.20−αᵢ)/J per §27.20. First apply **any** upper bound strictly
below $2.10/acre/year. That triggers futility even if all lower bounds are positive. Otherwise
require all eight lower bounds strictly positive. Test equality at both cutoffs, a single failing
contrast, an underpowered campaign and the one preregistered fresh-world extension. Keep θ=0.3
and 0.6 as sensitivities under the default θ=0 decision. No post hoc selection.

### What changed after checking the work packages

The first six follow-up tasks cover catalog behavior and its process test, two existing test
regressions, the operator report and its drift test. Three revisions of this plan added controls
for authority at the cut, replay across handoffs and the paired economic decision. Three more tasks
cover clock provenance, independent forecast verification and the two-future replay. Six passes
checked the resulting 19 review tasks including the earlier ten, the 624 original acceptance fields
and the 131 paths. They revised 3, 3, 4, 2, 3 and finally 0 tasks. The changes tightened inputs,
separation on replay, negative controls, logs, operator guidance and the reasons three standalone
repairs have no dependents. The B3 graph check and `bv` triage preceded the code changes.

| Work | Evidence or next action |
|---|---|
| `ff-wp-01-bcd.1` | [Claim library](../docs/delivery/artifacts/a0e6e2bf93d061660e1b3e6c6c3c7f1c4bc2fe7d704493680dd266fba7a9970a) on trj passed 558 with 20 ignored. Owner 130 survives signed-area error, exact tolerance and canonical decoding. Only test expectations changed. |
| `ff-wp-02-zuc.1` | [Sealer integration](../docs/delivery/artifacts/f21f500dcc25b573a5332fb235c115e11d839e567d363d7668323a79cfc2bc3d) on trj passed 7/7 under normal temp settings. The existing private short-directory helper let the delayed read execute. |
| `ff-wp-03-bmd.1` | [CLI library](../docs/delivery/artifacts/b7b9ee3bd5a79e2ca3d93c60ee3cd9f1199b9840f701cf10b88899021e819008) on ovh-a passed 52/52. `data catalog` validates roles before file I/O. A matching row can still contain products of different methods. |
| `ff-wp-03-bmd.2` | [Ten paired process cases](../docs/delivery/artifacts/6cabf39707159b1444236677e5f5f547962b2c89162007ffba5fa0b3be62fec5) with the [binary harness](../e2e/data_catalog_roles.py). Before the change, `--role observtion` exited 0 on an empty catalog and returned both keys on a populated one. Afterward both cases refused with 110/exit 2 and all ten passed, including the mixed source. |
| `ff-wp-10-o5t.3–4` | [Inventory and route evidence](../docs/delivery/artifacts/62706db8ef879607e16c5ef85ca60023b091bd012d6e1bc070c9cd45b072d2c5) and [10 tests on each source set](../docs/delivery/artifacts/b05b42b14349b436e7c3dcc17b38b291b5edd017cf6d81d0d7348e95795dfc36). Notice files and the eight possible CAS writes are visible independently of registry kind. |
| `ff-wp-08-w8c.5–6` | Open. After 065/278/280/282, join clock and author checks with the previous comparator tests before BD-289. Proof requires a positive witness and refused or excluded counterexamples after rebuild. |
| `ff-wp-10-o5t.5` | Open. After BD-141/186/342/345, run the changed-future and handoff controls before BD-347. BD-263 now also calls out the futility-first and equality cases. |

**Keep the two graph views distinct.** The authored plan regenerated with 624 tasks and 2,156 edges.
The extended tracker export reads the richer acceptance text. The BD-021 mention of SCOPE-01 is a
planted CI failure. BD-025 explicitly needs the 525 contract diagnostic. BD-440 compares the sibling
hash lift with BD-007. BD-446 refers to BD-009 verification and the waived BD-270 edge. Check
historical artifacts for those relationships when qualifying the records. Keep the documented owner
exceptions and the remaining dsr requirement. No generated plan table or verifier changed.

### Two more repairs from the verifier run

Running the full xtask library uncovered a stale negative fixture and a tracker regression. The
missing-past-milestone fixture named SEARCH as the immediate neighbor of REG-01. REG-LEGAL now
comes between them. The [input controls](../docs/delivery/artifacts/ce5b135ce77863edf5a93ccc8c0d359c3fd6f4794ef4f8900ac50c244f950c4d)
for `ff-wp-10-o5t.6` show that the planted edit removes only REG-01 and preserves all 106 other
rows. It still works with a new intervening neighbor. The WP-00 assertion counts 31 original
children. I moved the two R6 follow-ups to WP-10, which owns the M0 freeze at BD-330. Their
IDs, scopes and prerequisites are unchanged. The [xtask library rerun](../docs/delivery/artifacts/f1c73815beb2675d17b918207414e73dfc92b39be8fcbdf10284e497d3995c4b)
for `ff-wp-10-o5t.7` went from 1,144 passes and three failures to 1,147/1,147. The checks,
real registry and §36 refusal remained intact.

### Where to resume

Including both verifier tasks, the two reviews added 21 tasks. Ten have retained closure evidence.
The eleven open ones cover forecast evidence and authority (six), CLI help and its process check
(two), historical pin reproducibility (two) and the changed-future replay (one). These are part of
673 issues, comprising 652 tasks and 21 epics. Of the issues, 621 are open, three in progress and
49 closed. The 49 closures reference 43 outputs and six gate records. All 624 original done-when
texts remain present. The 2,310 blocking edges have no active cycle. After the additions, M0 has
165 unfinished tasks among 202 strict ancestors. The two diagnostic pin tasks remain outside the
milestone dependency path.

`bv` counts 28 actionable issues, including 21 epics and three active tasks. `br ready` gives four
unclaimed tasks. My first choice is `ff-wp-08-w8c.1` with `.2`. A valid forecast comparison depends
on recovering the actual baseline and the information available then. In parallel take
`ff-wp-09-zki.1` for truthful help and `ff-wp-00-a5b.1` for the dated pin assertions. Protect
the ongoing BD-021, BD-115 and BD-444 runs. The first two are ancestors of 591 and 478 unfinished
tasks respectively, with overlap.

The standard B3 check passed. Its optional plan export still flags the two ancestry candidates
and three citations discussed above. The exported task table remained byte-identical to the
pre-review export. Running `planning/tools/verify_all.py` in a private copy left one check red.
R6 P5 expects two commits to be absent from remote branches. Both now appear on those branches.
It also expects 0.08 GiB ±25% for FA and measured 0.059 GiB. Preserve the object checks while
separating historical observations from mutable branch membership and repository size.

### Verification after the repairs

The [run summaries, review tasks and remaining discrepancies](../docs/delivery/artifacts/3febc513e32e0fa494822a4b978763cd5b73f9fede9229622d0686146cd27c07)
record two RCH runs on `72d1d53` with explicit overlays. Use the workspace command above to repeat
the product tests. For the static checks use the commands in [AGENTS.md](../AGENTS.md) in a normal
checkout. The isolated worker needed its own history and a private index.

- **Product libraries and integration tests** on ts1, job `30149093326061716`, passed 3,741,
  failed 0 and ignored 51 across 124 summaries. Both 1,000-seed protocol tests passed. The overlay
  was limited to the catalog implementation and the Claim and sealer tests. RCH initially withheld
  confirmation after reporting 24 filesystem differences, with the displayed paths under `target/`.
  Same-job recovery confirmed exit 0, terminal acknowledgment and source release. This rerun used
  a different worker from the original 98 failures. Storage admission still matters on every host.
- **18/18 static checks** on trj, job `30149093326061751`, including 49/49 closure reasons and
  50 verb rows with zero unchecked. An inherited Git directory interfered with a nested verb
  fixture. Removing it globally left the name check without tracked files. The final run isolated
  Git history to the two checks that needed it, loaded the HEAD index and verified all 1,101 scan
  inputs existed. No checker changed. This run included the tracker and retained closure outputs.
- **Formatting** still differs from rustfmt in data.rs, its exchange module and sealer.rs. The
  61 differences were identical on base and candidate after normalizing paths and line numbers.
  The 10 inventory tests passed again on the concurrent checkout. Its extra forest handlers
  remain outside the pinned Rust runs.
- These results exclude network lift and pin checks, live ingestion, two-host dsr qualification
  and independent human acceptance. They add no GateRecord. The recommendation remains to prove
  wedge feasibility before scaling, with witnessed inputs and a replayable comparison.

## Now: implementation, in bead order (br ready → critical path)

- [x] BD-001 workspace skeletons: commit 1795ae3, e2e 12/12, bead closed with the log sha256
- [x] BD-028 std-only TOML registry subset (FFOREST-REF-527): commit 6ed8294, bead closed
- [x] BD-006 refusal registry + xtask check-refusals/import-refusals: commit bdc6567, bead closed
  (gap for the owner: App. I has no part sub-block for 300-399/400-489/600-699/700-799, 103 rows unchecked)
- [~] BD-115 week-1 capture tooling: commit 78a9ebb; bead stays open on owner gates (see the bead comment):
  mirror account, User-Agent contacts, selection review, terms_sha256 pin rule, URLs, live run
- [x] BD-010 stack lock FMT-STACK-1 + xtask check-stack: commit 614ec0c, e2e stack_lock 17/17, bead closed
- [x] BD-007 gate registry FMT-GATE-1, hosts.toml, FMT-GATEREC-1 recorder: commits 9a9bb37 + 9789ec3, lib 228,
  e2e gate_record 11/11, bead closed (solo re-run, disclosed). Post-close: measurement-path race fixed with BD-004
  (two recorders in one process could share a path; found when the BD-004 tests changed parallel timing)
- [x] BD-004 milestone allowlists FMT-ALLOW-1, FMT-VERBPLACE-1, xtask check-allowlist: lib 274, e2e
  check_allowlist 17/17, committed-tree check ok (11 main, cap 12, 2 ingest); bead closed (solo re-run, disclosed)
- [x] BD-022 card conventions FMT-CARDCONV-1 (`fforest_core::card_conventions`, FFOREST-REF-531): lib 67, e2e
  card_conventions 3/3, BD-028 byte-identity tests 51/51; bead closed (solo re-run, disclosed)
- [x] BD-003 CONTRACT.md template, 20 stubs and xtask check-contracts (FFOREST-REF-525): lib 289, e2e
  check_contracts 6/6, committed tree ok (20 inventory contracts); bead closed (solo re-run, disclosed)
- [x] BD-002 ADR-NAME-01 and xtask check-names (FFOREST-REF-523): lib 304, e2e check_names 9/9; bead closed
  (solo re-run, disclosed; the real-tree run needs `git ls-files`, so the e2e's git-indexed clean copy stands in)
- [x] BD-008 xtask check-registries GATE-REG-01 (FFOREST-REF-528): lib 329 (+25), e2e check_registries 8/8,
  committed tree ok (53 H.1 rows, 1348 register lines, 103 gate rows, 20 §36 gates pending); bead closed (solo
  re-run, disclosed). Fixed 3 plan defects the check found (P4 §28.5 → action_classes.toml, P2 §8.6 →
  dimensionless_params.toml, H.1 hosts owner → §31.10); App. I fixture header re-pointed to the new plan sha
- [x] BD-005 registries/layers.toml (FMT-LAYER-1, 57 modules, 37 edges) + xtask check-layers GATE-LAYER-01
  (FFOREST-REF-524) + `--graph` FMT-LAYERGRAPH-1: lib 360 (+31, incl. the exhaustive 11×11 property), e2e
  check_layers 9/9, committed tree ok (13 packages, 0 inter-row edges today); bead closed (solo re-run, disclosed;
  check-names not re-run on the real tree: rch has no .git)
- [x] BD-626 xtask check-artifacts + `xtask::ci::CHECKS` table + br labels on all 31 WP-00 beads: lib 382 (+22,
  incl. the DAG metamorphic property), e2e check_artifacts 4/4, real tracker ok (31 declared, 59 implementation
  edges); bead closed (solo re-run, disclosed). rch excludes `.beads/`: tests read the copy staged at
  e2e/logs/tracker/ (BD-021's ci must stage it too)
- [x] BD-014 deny.toml + xtask check-deny (FFOREST-REF-518) + std-only gzip/tar reader `xtask::inflate`: lib 413
  (+31, incl. zlib conformance vectors and the required-skips property), e2e check_deny 8/8, real tree ok (0 external
  packages, 0 skips); real-archive run: asupersync-0.7.0 and fsqlite-0.1.19 found to be rider crates by bytes,
  serde and itoa not. Bead closed (solo re-run, disclosed)
- [x] BD-012 xtask check-pins (P-1 FFOREST-REF-518, P-10 FFOREST-REF-529) + check-features (P-5 FFOREST-REF-517) +
  std-only `xtask::sha1` for SHA-1 git tree ids: lib 454 (+41; real git fixture repos incl. a SHA-256 object-format
  repo, tree ids checked against `git rev-parse`, a seeded retrievability property), e2e check_pins 20/20, real tree ok
  (2 workspaces, 0 git pins; 13 forestry packages, 0 gates). stack.rs: a tag-only or missing commit/tree is now 529
  (was a generic decode error). Bead closed (solo re-run, disclosed)
- [x] BD-017 xtask check-lifts (FMT-LIFT-1 registries/lifts.toml; replay with zero fuzz and zero offset; drift
  FFOREST-REF-519, an uncited lift or analogue FFOREST-REF-525) + lift/analogue citations in check-contracts: lib 495
  (+41), e2e check_lifts 12/12 (real nested `cargo test` goldens pass and fail), L-08 (xtask::blake3) seeded with its
  patch and golden `blake3_b3sum::golden_l08`, A-01..A-05 seeded, M0 citations written. L-08 reports `candidate` on the
  real tree until FF-SIM-00 has a FMT-STACK-1 row. Bead closed (solo re-run, disclosed)
- [x] BD-018 FMT-VERBS-1 schema (`xtask::verbs`), registries/verbs.toml with the seven staged substrate rows,
  `xtask check-verbs --static` (malformed row 218; probes 519/523/525 run in-process), FMT-DRIFT-1 record/probe
  verification (`xtask::drift`, digest checked against b3sum) and the verb arm of check-contracts: lib 541 (+46), e2e
  verbs_static 14/14, real tree ok. Bead closed (solo re-run, disclosed)
- [x] BD-019 `xtask substrate-probe` (`xtask::drift::probe`): P-6 drift probe over git stack rows (release-tag
  candidate; NewTag, RetargetedTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlob, CardBlob,
  WorkerEdgeChanged, PinUnreachable), FMT-DRIFT-1 store `docs/delivery/drift/<k>/<probe>.json` (append-only, exact
  re-run returns the prior record), per-move NoOp/RePin with verified GATE-SUB-01/LIFT-01/CARD-01a records, STACK-AMEND
  draft on RePin: lib 572 (+32 probe tests), e2e substrate_probe 11/11. Bead closed (solo re-run, disclosed)
  Post-close fix 0172de7: only an earlier quarter's record feeds RetargetedTag history (same-quarter re-runs re-derive)
- [x] BD-023 GATE-SCOPE-01: check-allowlist measurement mode + shared gate-controls runner (c281f48); record
  4e1fbb61… run 1 Pass on mac-arm64-01 at 0fa28ea (5 planted controls observe 523); e2e 9/9. Outside dsr (owner ruling)
- [x] BD-024 GATE-LAYER-01: check-layers measurement mode, M0-M4 full-graph fixture + generator (67ea528); owner §31.5
  amendment market::basket after woodflow (548afca); record fa18aa2e… run 1 Pass at 548afca (7 controls observe 524)
- [~] BD-025/026 (contracts, registries; both green on main) and BD-446 GATE-LIFT-01 (owner dropped the BD-270 edge)
- [x] check-close-reasons: a gate= close needs a verdict that closes its run (0fa28ea; §36.1)
- [~] BD-027 GATE-SUB-02 code done: `drift::gate_measure` (quarter, at, probe re-derived, moves, undecided_moves,
  repin_without_three_gates), `substrate-probe --record` writes it under `xtask gate record`, recorder clean-checkout
  admits new docs/delivery/drift/ files: lib 577 (+3 measure, +1 gates), e2e gate_sub_02 11/11 (step 10
  close_reason_accepted added after BD-009). OPEN: the real quarter-1 record needs the owner's hosts.toml row
- [x] BD-009 `xtask check-close-reasons` (§0.4/L5): gate= (verified export, own bead, registered run; 240) or
  output=<hex> command=<JSON argv> (one BLAKE3-named file under docs/delivery/artifacts/); duplicates after
  normalisation; 24 unit tests, e2e 9/9. The real tracker failed 17/17 closed rows (prose reasons): each bead's e2e
  was re-run (16 at 2e9eda4, BD-007 at ffdbf8e), its ndjson retained under docs/delivery/artifacts/, and the bead
  re-closed with an output= reason; the real tracker now passes 17/17
- [x] BD-011 `xtask check-runtime-ids` (P-2, §30.5/§30.6): per participating workspace (main, ingest; mcp,
  worker-fsim, experimental once they have a Cargo.toml) the asupersync ids from Cargo.lock + cargo metadata, with
  shortest dependency paths; 515 (>1 id; a non-Main row's crate carrying a runtime into main; zero ids once FF-AS-00
  is admitted), 518 (origin/version vs the row pin; FF-AS-00 resolved features = row features; carried runtimes
  answer to the carrier's pin), 563 (fa / fa-* after normalising, or FF-FA-00's repository as a git source); --json
  P-8 report; 20 unit tests (incl. property), e2e 9/9; real tree exit 0 (main and ingest: 0 ids)
- [x] BD-013 `xtask check-caps` (§30.8, INV-CX-1): resolves every path in every target of both workspaces (use
  trees, aliases, re-exports, globs, `super`/`self`/`crate`, test targets and `#[cfg(test)]` scope) to a canonical path
  and refuses 516 for runtime-only (asupersync, open_child_region, threads, RNG), entropy providers, clock, process,
  S0/K fs/net/env (B3D-WP-00-33 fixture predicate), S0/K build scripts, the three fforest-claim capability paths and
  every stack row's `confined_to`; --json P-8 report; ci row. The real tree had 12 findings, all fixed: fforest-core
  tests embed their fixtures (include_bytes!; the registry corpus check moved to xtask/tests/registry_corpus.rs), and
  xtask spawns no threads (gates stdin written inline, lifts golden output via a temp log, the measure-dir race test
  reworked). Unit tests incl. property; e2e 20/20
- [x] BD-016 FMT-CROSS-1 `registries/crossings.toml` (16 rows: 14 INV-SUB-1 table rows, FA and CLI envelope two-way),
  `xtask check-crossings` (522: main->ingest/worker-fsim/mcp Cargo edges at any target, banned crates in main's lock
  outside FF-AS-00's set, off-list path deps from sealed closures, INV-CX-4 never-named paths, registry defects; 563: FA
  packages in any forestry lock) and `xtask check-formats` (520: sibling types reachable from FMT-doc'd types). 47 unit
  tests incl. determinism/removal property and real `cargo metadata` temp workspaces; e2e 12/12
- [x] BD-015 `xtask check-licences` (§30.7 G-RIDER) and FMT-DISTTGT-1 `registries/distribution_targets.toml` (M0:
  `version = 1`, no rows). Internal mode: every external lock package from the Cargo registry cache by checksum, rider
  crates (root LICENSE*/license-file member, not the manifest field) need an [[archive_licence]] row, rows' archive
  and member bytes and the lines 12–62 rider slice (518/8; a missing .crate exits 5). Release mode `--artifact
  --target`: held rows, unlisted/unapproved/restricted targets, artifact bytes, tar/tar.gz/zip only, root LICENSE
  rule, rider slice (269/7). zip reader added (std); 50 unit tests incl. slice-only property; e2e 15/15
- [x] e2e collectors (15 scripts) find the step marker anywhere in a line: cargo -q's progress dot could prefix a step
  line under rch and drop a passed step (seen once: gate_record.sh 10/11, exit 8)
- [x] BD-020 tests/planted/ (30 fixtures: the 27 listed §30.11/§31.10 negatives, 22 active and 5 pending on BD-750 x2,
  BD-117, BD-077 x2; a second names fixture; controls clean-tree and xtask-tooling-bin) and `xtask planted`: each
  active fixture is applied to a scratch copy of the tree (git ls-files less archives, a fresh git repo), then `xtask
  ci` steps 1-2 run in B3D-WP-00-22 order (`ci::order`), plus the owner's extra run and step 3 when declared. Pass
  means owner code + exit + needle and a nonzero run; a pending fixture fails once its owner closes; results in
  target/planted/results.ndjson. Fixtures reuse the BD-004 .plant/.edit grammar, offline path stand-ins,
  built origin repos (unreachable pin, L-08 replay) and fixture CARGO_HOMEs. Runs sequentially (xtask spawns no
  threads). 19 unit tests; e2e 36/36
- [x] BD-627 `xtask schedule` (§41.2 schedule model, not a ci step) and owner-set `registries/schedule.toml` (the
  fence: runs, default_p50 and owner set; seed, rework_q, default_p90, agent and specialist caps commented out, so the
  real report exits 8 naming them until the owner fills them). Lognormal durations from br `p50:`/`p90:` labels,
  `res:` classes and caps, rework on technical edges, SplitMix64; P10/P50/P90 per milestone closer, critical-path
  bottleneck shares, §40.8 agreement nodes (late ones drawn conditional on elapsed days, with dependents' P90 shift),
  refit per class at >= 10 closed beads. Day 0 = root commit date; now = the export's latest timestamp. Minimal
  `xtask::capabilities` reader (id, beads). 37 unit tests incl. the constant-duration critical-path property; e2e 8/8
- [~] BD-021 `xtask ci` (open: the xtask digest is not re-derived). One command for dsr: refuses a dirty or partial
  checkout and an unregistered host (240); the §31.10 step order (gate checks, registered checks by bead,
  `cargo test --locked` per workspace, `xtask planted`); every step runs, exit = first failing step's (1, signals and
  spawn failures map to 8); outputs kept under target/ci/<commit>/run-<n>-<host>/; FMT-CIRECEIPT-1 receipt appended to
  the commit's `refs/notes/fforest-ci` note (union-merge safe); `ci compare` and `ci verify-receipt [--notes]` (hosts
  read at <old>). docs/delivery/ci_dsr.md has the dsr entry and procedure. Also fixed in `xtask planted` (BD-020): a
  fixture's cargo test now builds into its own target dir (shared artifacts poisoned the clean tree's next test run).
  OPEN: rebuilding xtask from a checkout gives a different digest (debug builds embed the path), so the "xtask digest
  re-derivable" clause needs a reproducible build recipe and a same-os/arch build host
- [x] BD-440 / BD-442 L-01 BLAKE3 and L-03 Philox4x32-10 lifts (a319f86): replayable patches, provenance headers,
  FMT-LIFT-1 rows; goldens generated by the origin crates at FF-SIM-00 (L-01: 10^4 inputs + official test vectors;
  L-03: keyed streams by per-key BLAKE3 + first block, plus Random123 KATs), embedded with include_str!;
  `xtask/golden_gen` regenerates them and check-lifts reports the generator rows met. 969e681: L-01 and L-08 also
  exclude the origin's #[ignore]d timing A/B test (642–761), so check-caps reports 0 findings. e2e 14/14 and 13/13 at
  d8e0da7 (artifacts a7e68ae2…, e8329af3…). Closed b8908cf on re-runs with check-lifts `verified` (FF-SIM-00 row):
  L-01 14/14 (f2d3ac69…), L-03 13/13 (24c3be17…). GATE-LIFT-01 is BD-446's
- [x] BD-441 L-02 deterministic math lift (205b2e4): fs-math det, det/extended, eft, dd, payne →
  fforest-core::lift (9 patches: headers + 19 crate-path rewrites); golden 10^4 Dd sums + sin/cos/tan of 10^4 args
  (5,000 > 2^20) vs origin.json from `golden_gen/run.sh L-02`; L-01/L-03 regenerate byte-identical. e2e 22/22
  (artifact 5cd29b05…). Closed b8908cf on a re-run with check-lifts `verified`: 22/22 (b967c158…)
- [x] BD-443 L-04 fs-eproc lift (6be7971): lib/bernoulli/hardening → fforest-verify::monitors::eproc (7 patches;
  lib.rs 506–842 excluded); golden 10^3 seeded monitor paths (per-path BLAKE3 traces + combinators) vs origin.json
  from `golden_gen/run.sh L-04`; L-01..L-03 regenerate byte-identical. e2e 19/19 (artifact 6c11d6d5…). Closed on a
  re-run with check-lifts `verified`: 19/19 (19ad6333…), after graph_no_fs_crates was narrowed to package names
  (asupersync's `fs_*` test targets had tripped its name scan)
- [x] BD-445 L-06 Sobol/Owen lift (ea7ed47): fs-rand qmc.rs 30–31, 47–217 → fforest-core::lift::qmc (2 patches: header and
  exclusions; Owen re-key onto lift::philox in the origin's word layout); golden Sobol d=1–10 × 10^4 and 16 Owen seeds
  × 1,088 points vs origin.json; e2e 15/15 with check-lifts `verified` (artifact 3cdcaf28…). Code by a forked agent
- [x] FF-SIM-00 (Lift, Main) and (Lift, Ingest) stack rows: Export `frankensim` @ f2cc89fb, tree a74928e5, RemoteRef
  refs/heads/main (owner-approved 2026-12-01). Data/Worker rows stay withheld (constellation revs [U]); FF-FA-00 still
  unpushed (M4). Real-tree check-lifts/check-pins now need the network (offline: `unchecked`, exit 5)
- [x] Layout: every crate under its workspace's `crates/` (680726a); xtask resolves crate dirs through
  `ClosureId::crate_dir`; lift patches re-pinned for the new target paths; open beads' paths rewritten (a880f08;
  closed beads keep the old layout; 26 beads carry a layout note instead where br's size bound or plan fidelity
  requires the old text)
- [x] Repaired on main (d8e0da7): check_contracts_e2e counts the inventory; three planted negatives add their
  dependency under the existing [dependencies]
- [x] The original core Clippy and BD-001 placeholder failures were addressed
  by `2ea8721` in **ff-0r08**. The [skeleton run](../docs/delivery/artifacts/0b5e664e859ea2e8ae59504a51eb326c3096434e01723da3e22ea39d23e11e64)
  includes a passing `placeholders` step. This is historical evidence.
- [ ] Owner: register a build host alongside `mac-arm64-01` for `xtask ci` (same os/arch so the
  xtask digests can agree) and add the franken_forestry entry from docs/delivery/ci_dsr.md to ~/.config/dsr/repos.yaml
- [ ] Owner: fill `registries/schedule.toml` (seed, rework_q, default_p90, caps.agent, caps.specialist) before the
  first schedule report (B3D-WP-00-27)
- [x] Register the local host for `xtask substrate-probe`. Commit `0fbfebe`
  added `mac-arm64-01` in `registries/hosts.toml`.
- [ ] Owner: FF-SIM-00/FF-FA-00 need real commit+tree ids with a pushed ref or a bundle under docs/delivery/bundles/
  before check-pins can verify them (today they carry no git pin); FF-NIX-00/FF-ED25519-00 rows must exist before any
  nix or ed25519* dependency lands (check-pins refuses one with no row)
- [ ] Then follow `br ready` in priority order, and use `bv --robot-plan` to choose among parallel tracks. Mark each
  bead in_progress when started and close it only with evidence (§0.4 close-reason form)

## Bead graph (B5)

- [x] B5 R1 agent: verified (br_check problems=0) and committed in 0e05b62
- [ ] FROZEN after R1: no further polish rounds and no probe; the cross-model agy round is deferred as recorded
  debt. Fix a bead only when implementation exposes a real defect in it. Reason: deliverable count 0 vs 645
  planned beads (anti-ceremony)

## Repo hygiene

- [ ] Push to origin after each bead or small group of beads (Landing the Plane)
- [ ] Update CHANGELOG.md when M0 capabilities land, not on every commit
- [x] Update the README status banner to describe M0 foundations (`72d1d53`).

## Owner items (the user's to decide)

- BD-626 optional downstream reads, left undeclared because declaring them exits 8 by design: BD-004 reads
  FMT-VERBS-1 (BD-018, a descendant) only when the file exists; BD-627 reads reg:capabilities (BD-645) and
  reg:partners (BD-620), both WP-20. Options: keep them undeclared, add an optional-read label form, or reorder
- BD-008 owner-citation reading: a row passes when at least ONE named owner section cites its path (lenient);
  the strict reading (every named section) would flag 4 rows (refusals App. I, protocols §23, dialects §24,
  kernels §27.14). Confirm lenient, or say strict and I will fix those 4 owner cells

- [ ] FF-SIM-00 is on frankensim origin/main: confirm it was intended, then update the plan and the r6_P5 check
- [ ] Six owner rulings in planning/beads/B3_OWNER_QUEUE.md (03-43, 03-71, 07b-13, 07b-16, 15a-07, 20-59)
- [ ] Stray scratch dir "$BUILD_SSD/tmp/brconv/b3/WP-16 /" (trailing space): delete only on the user's exact command
- [ ] The empty nested repo planning/brenner/.git: removing it needs the user's say-so
- [ ] BD-115 owner gates (listed in the bead comment) and the terms_sha256 pin rule the bead lacks
- [ ] FF-SIM-00 / FF-FA-00 tree ids (B3D-WP-00-31(2)): both commits exist in the local clones; the owner supplies them
  (until then L-08 stays `candidate`: check-lifts can replay it only from a FF-SIM-00 pin or `--origin <clone>`)
- [ ] FF-NIX-00 / FF-ED25519-00 pins; FF-ORA versions and licence lines (FF-ORA-CURL row withheld until then)
- [ ] registries/hosts.toml [[host]] rows for each recording machine before the first real `xtask gate record`
- [ ] BD-004: milestone-close ADRs (approval_path/sha256) for M1-M4 rows; OPEN-SCOPE-1 slot-12 ratification if used;
  review the M2-M4 boundaries reading (only fforest-gym::arena kept: "->split" names no crate)
- [ ] .beads/issues.jsonl carries br's `created_by` = the local OS username on every bead and comment (645 rows,
  public since the first beads commit). Options: set a generic br actor for future writes, and/or rewrite the field
  (history keeps the old value unless rewritten); the user's call
- [ ] BD-022: confirm the registered axis `moisture_content` (read from manifest.tsv line 10 at the frankensim pin
  in the local clone) and the module placement `fforest_core::card_conventions` (kept out of `registry` so the
  BD-028 byte-identity test still holds)

## Known infrastructure facts

- rch: a remote Linux build returns foreign artifacts (RCH-E327, exit 102). The darwin worker was refused on
  disk_headroom. e2e builds use a private CARGO_TARGET_DIR with RCH_ALLOW_FOREIGN_ARTIFACTS=1, and cargo test runs
  remotely. `cargo run` also runs remotely: the program's stdout arrives on local stderr followed by an `[RCH]`
  trailer, target/ is not synced (planted e2e inputs go under .scratch/), and the exit code is propagated.
