# Hand networks

`common-tone-camera` contains two small neural networks from Google's MediaPipe. They run inside the program and need no connection.

| File | Does | SHA-256 |
|---|---|---|
| `hand_detector.tflite` (2 339 878 bytes) | Finds palms in a 192 x 192 picture | `945f713bc23570bd4ed60f848c401dc8eaf95713183d43ba14cf12e467d27a7d` |
| `hand_landmarks_detector.tflite` (5 478 949 bytes) | Finds 21 landmarks in a 224 x 224 crop, tells right from left | `6acda74af3fbf40e68265c20c7394b2bad81a16a481dcd79ad7a081887c3d6b9` |

## Origin

- Address: <https://storage.googleapis.com/mediapipe-models/hand_landmarker/hand_landmarker/float16/1/hand_landmarker.task>
- Version: Google's "HandLandmarker (full)", float16, version 1, last changed 26 April 2023. The landmark network names itself `handskeleton_handflag_handedness_full_2021_10_07_v0`.
- SHA-256 of the download (7 819 105 bytes): `fbc2a30080c3c557093b5ddfc334698132eb341044ccee322ccf8bcf3607cde1`. Its MD5 agrees with the one Google's server states.
- Fetched on 27 December 2026. The download is a zip archive with exactly these two files. They are unchanged: no conversion, no retraining.

To repeat it: download, compare the SHA-256, `unzip hand_landmarker.task`, compare again.

## Licence

Apache License 2.0, in `LICENSE` (the copy from <https://github.com/google/mediapipe>). Google's model card for these two networks, "MediaPipe Hands (Lite/Full)", October 2021, says "Licensed under Apache License, Version 2.0": <https://storage.googleapis.com/mediapipe-assets/Model%20Card%20Hand%20Tracking%20(Lite_Full)%20with%20Fairness%20Oct%202021.pdf>.

The card also says what the networks are not for: gloves, hands that hold things, hands with much jewellery or tattoos may not be found, and recognising or watching people is out of scope. We use them for neither.

The arrangement of the 2016 anchors, the crop sizes and the way of following a hand from picture to picture are those of MediaPipe's hand tracking graph (Apache-2.0). The code here was written anew in Rust.

## Test photographs

`tests/pictures.rs` compares the results with Google's own on Google's test photographs. Google distributes them as test data of the Apache-2.0 repository, but states no licence for each photograph, so they are not included. To run the test, put these files into a folder and set `CT_HAND_PICTURES` to it:

- `fist`, `pointing_up`, `pointing_up_rotated`, `thumb_up`, `victory`, `left_hands`, `right_hands`, `male_full_height_hands` with `.jpg` from `https://storage.googleapis.com/mediapipe-assets/tasks/testdata/vision/`
- the first five with `_landmarks.pbtxt` from `https://raw.githubusercontent.com/google/mediapipe/master/mediapipe/tasks/testdata/vision/`
