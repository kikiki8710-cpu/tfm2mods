(() => {
    const host = globalThis.chrome?.webview;
    if (!host) return;

    let nextId = 0;
    let pending = null;
    host.addEventListener('message', ({data}) => {
        if (!pending || data?.id !== pending.id) return;
        const {resolve, reject, timer} = pending;
        pending = null;
        clearTimeout(timer);
        if (data.error) reject(new Error(data.error));
        else resolve(data.text);
    });

    globalThis.tfm2CommunityPrivateProvider = {
        id: 'openai',
        name: 'OpenAI',
        help: 'OpenAI 키는 Windows의 TFM2Community 폴더에 있는 openai-key.txt에서 설정합니다.',
        async generate(prompt, maxTokens, galleryVoice) {
            if (pending) throw new Error('다른 AI 요청을 처리 중입니다.');
            return new Promise((resolve, reject) => {
                const id = ++nextId;
                const timer = setTimeout(() => {
                    pending = null;
                    reject(new Error('OpenAI 응답 시간이 초과됐습니다. 다시 시도해 주세요.'));
                }, 250000);
                pending = {id, resolve, reject, timer};
                try {
                    host.postMessage({kind: 'generate', id, prompt, maxTokens, galleryVoice});
                } catch (error) {
                    clearTimeout(timer);
                    pending = null;
                    reject(error);
                }
            });
        }
    };
})();
