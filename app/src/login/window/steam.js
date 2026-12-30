// The web view does not await a Promise. Signal completion with a fixed title.
// Only the script on this same page can read the reply. No IPC is installed.
(url, ready) => {
    window.glmFamilyReply = null;
    fetch(url, {mode: "same-origin", credentials: "same-origin", redirect: "error", cache: "no-store"})
        .then(async response => {
            const reader = new FileReader();
            reader.onload = () => {
                window.glmFamilyReply = {
                    status: response.status,
                    result: response.headers.get("x-eresult"),
                    body: reader.result.split(",")[1]
                };
            };
            reader.onloadend = () => { document.title = ready; };
            reader.readAsDataURL(await response.blob());
        })
        .catch(() => { document.title = ready; });
}
