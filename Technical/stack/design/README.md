# FX Stack pedalboard study

[Build plan](PLAN.md) · [Control map](controls.csv) · [Current plug-in](../README.md)

Download [pedalboard.html](pedalboard.html) from the file view and open the saved file in your browser. It runs offline. Pick **Two clocks**, move D above C, then turn Wet C in the Push view. Switch to Live to see the same value beside C. The study is silent and resets when you reload it.

## Desktop rack

Each face has two effect controls, Wet and a bypass switch. The pictures respond to settings. Use the letter grips or arrows to change the order.

![Six different metal pedal panels in the desktop design](rack.png)

## Max for Live

The device strip is 169 pixels tall. This study shows the proposed left-to-right layout and shares the master controls with the desktop view.

![Six horizontal miniatures for Live Device View](live.png)

## Push

The six pictures follow signal order. The first six encoders stay in A–F order. Hide the experimental display to try the bank-only layout. The hardware display still needs verification in Live and on Push.

![Push bank design with the optional display enabled](push.png)

## Check the study

From the repository root, run `python3 Technical/stack/design/check.py --captures target/pedalboard-study` with Playwright and Chromium installed. The check compares the captured CLAP control map and the Rust preset declarations to the browser model. It exercises editing and recall in the study at multiple viewport sizes.
