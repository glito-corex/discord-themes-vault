const { contextBridge, ipcRenderer } = require("electron");
contextBridge.exposeInMainWorld("vault", {
  i18n: ipcRenderer.sendSync("i18n"),
  window: action => ipcRenderer.send("window", action),
  setLanguage: language => ipcRenderer.send("language", language),
  openLink: key => ipcRenderer.send("link", key),
  live: command => ipcRenderer.invoke("sb:live", command),
  list: () => ipcRenderer.invoke("library:list"),
  import: () => ipcRenderer.invoke("library:import"),
  setCategory: (id, category) => ipcRenderer.invoke("library:category", id, category),
  remove: id => ipcRenderer.invoke("library:remove", id)
});
