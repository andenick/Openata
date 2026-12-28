// Live starts and stops both clocks. Local mode only takes the first transport
// position, then uses absolute deadlines so scheduler jitter does not accumulate.
var localPulseTask = new Task(localPulse, this), localRunning = false, localDue = 0, localPos = 0;
var lastHostTick = 0, liveBpm = 120;
hostTick.immediate = 1;
function hostTempo(v) {
  if (!(v > 0)) return;
  liveBpm = v;
  if (typeof bpm !== "undefined") bpm = v;
  if (typeof beatMs !== "undefined" && P.follow_live) beatMs = 60000 / v;
}
function cancelLocal() { localRunning = false; localPulseTask.cancel(); }
function hostPlaying(on) { if (!on) cancelLocal(); playing(on); }
function hostTick(beats) {
  if (!awake) return;
  lastHostTick = now();
  if (P.follow_live) {
    if (localRunning) cancelLocal();
    tick(beats);
  } else if (!localRunning) {
    localRunning = true; localPos = beats; localDue = now(); localPulse();
  }
}
function localPulse() {
  if (!awake || P.follow_live || !localRunning) { cancelLocal(); return; }
  // A missed transport stop must not leave a local sequencer playing forever.
  if (now() - lastHostTick > Math.max(250, 3 * localStep * 60000 / liveBpm)) {
    cancelLocal();
    if (typeof stopped === "function") stopped();
    return;
  }
  tick(localPos);
  localPos += localStep;
  localDue += localStep * 60000 / P.manual_bpm;
  localPulseTask.schedule(Math.max(1, localDue - now()));
}
