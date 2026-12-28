# FX Stack Display Lab

For a disposable test on **Live 13 with Max 9.2 or later and Push 2 or 3**. The [ordinary Max effect](../../Openata%20Extras/FX%20Stack/README.md) works independently of this experiment. Keep the standard version for an existing Set.

![Simulated Push frame after moving D before C and raising Wet D](preview.png)

1. Open the frozen **Openata FX Stack Display Lab.amxd** in an empty audio track. Select the device on Push. Start on Main with the **Banks** switch at lower right. Check names and encoders first.
2. Click **Banks** to switch to **Screen**. The top row shows the audio path. The white frame marks the last changed letter, which may also come from automation. The bottom row always describes **Main**, even on another bank. Turn off Screen when selecting and using other banks.
3. Move D earlier once from the default order and turn Wet D to 65%. Compare the result with the preview. Confirm color, orientation and meter direction. Switch devices, return, disconnect and reconnect. A blank or stale image, high load or any Max Console error is a reason to return to Banks.
4. Click **Screen** to return to **Banks**. Check that Push resumes the ordinary parameter view. If necessary delete this lab instance and use the standard device. Neither build installs a control surface or changes pad playing settings.

The [live.push reference](https://docs.cycling74.com/reference/live.push/) specifies the Live version, display switch and 960 × 160 four-plane char matrix in ARGB order. The renderer uses [JitterMatrix](https://docs.cycling74.com/apiref/js/jittermatrix/). Enabling primes a single cached frame. Further changes wait for a request from Live, at most one new frame per 67 ms. The first host request after a pause can reuse the cached frame without redrawing. There is no refresh timer. A matrix error requests the standard view. The switch is deliberately outside saved sound and automation.

The preview is the renderer's actual pixel buffer in a simulated Max runtime. The physical screen, Max object outlets, device selection, disconnect behavior and Push Standalone still need testing. The first trial should use controller mode with a computer.
