// ============================================================
//  Mixeur micro + soundboard (Web Audio), installé AVANT le code de Discord.
//  Les sons sont ajoutés au tout dernier moment, sur ce que WebRTC envoie :
//  la détection de voix et la réduction de bruit de Discord ne les coupent pas.
//
//      micro traité par Discord ─────────────► limiteur ──► envoyé au salon
//      son soundboard ─► niveau ─► volume ──►
// ============================================================
const { webFrame } = require('electron');

// exécutée dans le monde de la page : ne doit dépendre de rien d'extérieur
function install() {
  if (window.__SB__ || !window.RTCPeerConnection) return;
  const PEAK = 0.5; // crête maximale d'un son
  const RMS = 0.12; // niveau moyen maximal d'un son (les sons trop forts sont baissés)

  let ctx = null;
  let bus = null; // tous les sons passent par ce gain (volume de la soundboard)
  let curve = null;
  const mixes = new Map(); // RTCRtpSender -> mixage en cours
  const screenTracks = new WeakSet(); // son d'un partage d'écran : on n'y touche pas
  const sounds = new Map(); // id -> { buffer, level }
  let source = null;
  let seq = 0; // un ordre plus récent annule les précédents

  function audio() {
    if (!ctx || ctx.state === 'closed') {
      ctx = new AudioContext({ latencyHint: 'interactive' });
      bus = ctx.createGain();
      // limiteur : transparent jusqu'à 0.8, arrondit au-delà au lieu de saturer
      curve = new Float32Array(2049);
      for (let i = 0; i < curve.length; i++) {
        const x = i / 1024 - 1;
        const a = Math.abs(x);
        curve[i] = a <= 0.8 ? x : Math.sign(x) * (0.8 + 0.19 * Math.tanh((a - 0.8) / 0.19));
      }
    }
    if (ctx.state === 'suspended') ctx.resume();
    return ctx;
  }

  // ---------- un mixage par piste envoyée ----------
  function createMix() {
    const c = audio();
    const limiter = c.createWaveShaper();
    limiter.curve = curve;
    const output = c.createMediaStreamDestination();
    bus.connect(limiter);
    limiter.connect(output);
    const mix = { original: null, input: null, limiter, track: output.stream.getAudioTracks()[0] };
    mix.setInput = (track) => {
      if (mix.input) mix.input.disconnect();
      mix.original = track;
      mix.input = null;
      if (track) {
        mix.input = c.createMediaStreamSource(new MediaStream([track]));
        mix.input.connect(limiter);
      }
    };
    mix.close = () => {
      mix.setInput(null);
      try { bus.disconnect(limiter); } catch (_) {}
      limiter.disconnect();
      mix.track.stop();
    };
    return mix;
  }
  const isVoice = (t) => !!t && typeof t === 'object' && t.kind === 'audio' && !screenTracks.has(t);

  const md = navigator.mediaDevices;
  if (md && md.getDisplayMedia) {
    const realDisplay = md.getDisplayMedia.bind(md);
    MediaDevices.prototype.getDisplayMedia = async function (options) {
      const stream = await realDisplay(options);
      stream.getAudioTracks().forEach((t) => screenTracks.add(t));
      return stream;
    };
  }

  const PC = RTCPeerConnection.prototype;
  const realAddTrack = PC.addTrack;
  const realAddTransceiver = PC.addTransceiver;
  const realRemoveTrack = PC.removeTrack;
  const realClose = PC.close;
  const realReplace = RTCRtpSender.prototype.replaceTrack;
  const trackProp = Object.getOwnPropertyDescriptor(RTCRtpSender.prototype, 'track');
  const owners = new WeakMap(); // sender -> connexion

  function remember(pc, sender, mix) {
    owners.set(sender, pc);
    mixes.set(sender, mix);
  }
  function release(sender) {
    const mix = mixes.get(sender);
    if (!mix) return;
    mixes.delete(sender);
    mix.close();
  }

  PC.addTrack = function (track, ...streams) {
    if (!isVoice(track)) return realAddTrack.call(this, track, ...streams);
    const mix = createMix();
    mix.setInput(track);
    const sender = realAddTrack.call(this, mix.track, ...streams);
    remember(this, sender, mix);
    return sender;
  };

  PC.addTransceiver = function (what, init) {
    if (!isVoice(what)) return realAddTransceiver.call(this, what, init);
    const mix = createMix();
    mix.setInput(what);
    const transceiver = realAddTransceiver.call(this, mix.track, init);
    remember(this, transceiver.sender, mix);
    return transceiver;
  };

  RTCRtpSender.prototype.replaceTrack = function (track) {
    let mix = mixes.get(this);
    // Discord retire le micro : on garde le mixage pour que les sons passent quand même
    if (mix && (track === null || isVoice(track))) {
      mix.setInput(track);
      return Promise.resolve();
    }
    if (mix) release(this);
    if (!isVoice(track)) return realReplace.call(this, track);
    mix = createMix();
    mix.setInput(track);
    mixes.set(this, mix);
    return realReplace.call(this, mix.track);
  };

  // Discord doit voir SA piste : s'il la coupe (détection de voix), seul le micro est coupé
  Object.defineProperty(RTCRtpSender.prototype, 'track', {
    configurable: true,
    enumerable: true,
    get() {
      const mix = mixes.get(this);
      return mix ? mix.original : trackProp.get.call(this);
    },
  });

  PC.removeTrack = function (sender) {
    release(sender);
    return realRemoveTrack.call(this, sender);
  };
  PC.close = function () {
    [...mixes.keys()].filter((s) => owners.get(s) === this || this.getSenders().includes(s)).forEach(release);
    return realClose.call(this);
  };

  // ---------- indicateur "je parle" ----------
  // En détection de voix, Discord annonce au serveur vocal que tu te tais (message op 5),
  // et les autres n'entendent plus rien. Pendant un son, on annonce que tu parles.
  const voice = new Map(); // WebSocket vocal -> { ssrc, speaking : la vraie valeur voulue par Discord }
  const realSend = WebSocket.prototype.send;
  let forcing = false;

  function watch(socket) {
    let v = voice.get(socket);
    if (v) return v;
    v = { ssrc: null, speaking: 0 };
    voice.set(socket, v);
    socket.addEventListener('message', (e) => {
      if (typeof e.data !== 'string') return;
      try {
        const m = JSON.parse(e.data);
        if (m.op === 2 && m.d.ssrc) v.ssrc = m.d.ssrc; // connu même si tu n'as pas encore parlé
      } catch (_) {}
    });
    socket.addEventListener('close', () => voice.delete(socket));
    return v;
  }

  WebSocket.prototype.send = function (data) {
    if (typeof data === 'string' && /\.discord\.media\b/.test(this.url)) {
      try {
        const v = watch(this);
        const m = JSON.parse(data);
        if (m.op === 5) {
          v.ssrc = m.d.ssrc;
          v.speaking = m.d.speaking;
          if (forcing && v.speaking !== 2) { // 2 = son d'un partage d'écran
            m.d.speaking |= 1;
            data = JSON.stringify(m);
          }
        }
      } catch (_) {}
    }
    return realSend.call(this, data);
  };

  function setSpeaking(on) {
    if (on === forcing) return;
    forcing = on;
    voice.forEach((v, socket) => {
      if (socket.readyState !== WebSocket.OPEN || v.ssrc === null || v.speaking === 2) return;
      const speaking = on ? v.speaking | 1 : v.speaking;
      realSend.call(socket, JSON.stringify({ op: 5, d: { speaking, delay: 0, ssrc: v.ssrc } }));
    });
  }

  // diagnostic écrit dans debug.log : est-ce que l'audio part vraiment pendant un son ?
  async function diagnose() {
    const read = async (sender) => {
      const r = { packets: 0, level: 0 };
      (await sender.getStats()).forEach((s) => {
        if (s.type === 'outbound-rtp') r.packets += s.packetsSent;
        if (s.type === 'media-source') r.level = s.audioLevel || 0;
      });
      return r;
    };
    const lines = ['[soundboard] sockets vocaux : ' + JSON.stringify([...voice.values()]) + ' forcé=' + forcing];
    for (const [sender, mix] of mixes) {
      const a = await read(sender);
      await new Promise((r) => setTimeout(r, 500));
      const b = await read(sender);
      lines.push('  paquets en 0,5 s=' + (b.packets - a.packets) + ' niveau=' + b.level.toFixed(3) +
        ' micro actif=' + (mix.original ? mix.original.enabled : 'retiré') +
        ' encodages=' + JSON.stringify(sender.getParameters().encodings.map((e) => e.active)) + ' audio=' + ctx.state);
    }
    console.log('__DT_DUMP__:' + lines.join('\n'));
  }

  // ---------- lecture des sons ----------
  function silence() {
    setSpeaking(false);
    if (!source) return;
    source.onended = null; // sinon l'ancien son couperait l'indicateur du suivant
    try { source.stop(); } catch (_) {}
    source.disconnect();
    source = null;
  }

  // facteur qui ramène un son trop fort sous les limites (ne monte jamais un son faible)
  function level(buffer) {
    let peak = 0;
    let sum = 0;
    let loud = 0;
    for (let ch = 0; ch < buffer.numberOfChannels; ch++) {
      for (const v of buffer.getChannelData(ch)) {
        const a = Math.abs(v);
        if (a > peak) peak = a;
        if (a > 0.01) { sum += v * v; loud++; } // les silences ne comptent pas
      }
    }
    return Math.min(1, peak ? PEAK / peak : 1, loud ? RMS / Math.sqrt(sum / loud) : 1);
  }

  window.__SB__ = {
    has: (id) => sounds.has(id),
    stop() {
      seq++;
      silence();
    },
    setGain(value) {
      if (bus) bus.gain.value = value;
    },
    // data : contenu du fichier en base64, seulement la première fois
    async play(id, at, gain, data) {
      const mine = ++seq;
      const asked = performance.now();
      silence();
      const c = audio();
      let sound = sounds.get(id);
      if (!sound) {
        const bytes = Uint8Array.from(atob(data), (ch) => ch.charCodeAt(0));
        const buffer = await c.decodeAudioData(bytes.buffer);
        sound = { buffer, level: level(buffer) };
        if (sounds.size >= 20) sounds.delete(sounds.keys().next().value);
        sounds.set(id, sound);
      }
      const offset = at + (performance.now() - asked) / 1000;
      if (mine !== seq || offset >= sound.buffer.duration) return { mic: mixes.size > 0 };
      bus.gain.value = gain;
      source = c.createBufferSource();
      source.buffer = sound.buffer;
      const trim = c.createGain();
      trim.gain.value = sound.level;
      source.connect(trim);
      trim.connect(bus);
      source.onended = () => setSpeaking(false); // silence() remplace la source avant : pas de doublon
      source.start(0, offset);
      setSpeaking(true);
      setTimeout(() => { if (mine === seq) diagnose().catch(() => {}); }, 1500);
      return { mic: mixes.size > 0 };
    },
  };
}

if (/(^|\.)discord(app)?\.com$/.test(location.hostname)) {
  webFrame.executeJavaScript('(' + install.toString() + ')()');
}
