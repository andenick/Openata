# Windows, an Apollo USB interface and Push

How to set up Common Tone for playing live with a Universal Audio Apollo over USB and Ableton Push. The limits for buffer sizes and the Windows restriction come from the linked help pages; menu names on Push and in Live are from general knowledge and may differ in your version. **Nothing on this page has been tried on that hardware by us.**

## Who does what

- The Apollo's own processor runs only Universal Audio's plug-ins. Common Tone runs on the computer, like Live's devices. A faster computer helps; the Apollo does not.
- Universal Audio's USB Apollos are made for Windows only. Everything here assumes Windows and ASIO.

## Audio

1. In Live, Settings > Audio: Driver Type **ASIO**, Audio Device **Universal Audio** (the Apollo).
2. Sample rate **48 kHz**. Higher rates cost twice the work and Common Tone already oversamples inside, where it matters.
3. Buffer size, set in the Apollo's own console software:
   - **64 or 128** samples while playing pads. 128 samples at 48 kHz are 2.7 ms.
   - **512 or 1024** while mixing.
   - Stay below 2048: Universal Audio lists hosts becoming unresponsive at that size as a known problem.
4. If you hear crackles, raise the USB safety buffer in the console software first, then the buffer size.
5. Connect the Apollo to a USB 3 port on the computer itself, not to a hub. Set the Windows power plan to High performance.
6. Monitor instruments through Live. Monitor microphones through the Apollo console, with Live's track monitor set to Off, or you hear them twice.

## Which devices to keep off while playing

Some effects look ahead or work on blocks of spectrum and delay the whole Set, pads included. Live shows the delay when you point at a device's title bar. The table in `PERFORMANCE.md` lists the delay and the load of every plugin. While playing, switch on **Options > Reduced Latency When Monitoring** or leave high-delay devices for the mix.

## Push

- **Pressure.** On Push: Setup > Pads (Push 3: Setup > MPE and Pads). Choose **polyphonic** aftertouch, not channel. On Push 3 you can switch on MPE, which adds finger position (slide) and per-note bend. In Live, right-click the plugin's title bar and make sure **Enable MPE Mode** is on for MPE. Every Common Tone instrument has a **Touch** group: *Press to*, *Press depth*, *Slide to*, *Slide depth*.
- **Sensitivity.** Raise the pad sensitivity until a normal hit gives a velocity near 100, then use the Max for Live device **Dig** to fit the pressure curve to your hand.
- **Encoders.** The first eight parameters of every plugin are its most useful ones and land on the eight encoders. The next pages hold the rest in groups.
- **Movement.** Any knob can be recorded: right-click it, choose *Record a move*, then turn it, also from a Push encoder. The movement repeats in time with the song.
- **Drums.** In *Rudiment* and *Thud*, hold a pad and press harder for a roll in time.
- **Push 3 on its own** (standalone) runs only Max for Live devices, not plugins. Use the Max versions there.

## Camera

Run **Common Tone Camera** beside Live. See `CAMERA.md`.

## Sources

- Universal Audio, Apollo USB on Windows: https://help.uaudio.com/hc/en-us/articles/208139613
- Ableton, ASIO setup: https://help.ableton.com/hc/en-us/articles/360003149240
- Ableton, avoiding crackles and dropouts: https://help.ableton.com/hc/en-us/articles/209071469
