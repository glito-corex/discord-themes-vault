// Recopie ce que joue la soundboard dans le micro Discord (chargé après app.js).
(() => {
  if (!window.vault) return;
  const gain = () => (muted ? 0 : audio.volume); // "Écoute" coupée = tu n'entends pas, les autres si
  let warned = false;

  async function send(type) {
    const result = await window.vault.live({ type, id: current?.id, at: audio.currentTime, gain: gain() });
    if (type !== 'play' || !result) return;
    if (result.error) toast(result.error);
    else if (!result.mic && !warned) { warned = true; toast('Rejoins un salon vocal pour que les autres entendent'); }
    else if (result.mic) warned = false;
  }

  audio.addEventListener('playing', () => send('play'));
  audio.addEventListener('seeked', () => { if (!audio.paused) send('play'); });
  audio.addEventListener('pause', () => send('stop'));
  audio.addEventListener('emptied', () => send('stop'));

  // volume et bouton muet passent tous par applyOutput()
  const original = applyOutput;
  applyOutput = () => { original(); send('gain'); };
})();
