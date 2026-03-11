const state = {
    token: localStorage.getItem('nekoclaw_token'),
    gatewayUrl: null,
    ws: null,
    connected: false
};

const elements = {
    status: document.getElementById('status'),
    authContainer: document.getElementById('auth-container'),
    chatContainer: document.getElementById('chat-container'),
    authForm: document.getElementById('auth-form'),
    authError: document.getElementById('auth-error'),
    messages: document.getElementById('messages'),
    messageInput: document.getElementById('message-input'),
    sendBtn: document.getElementById('send-btn')
};

function updateStatus(text, type = '') {
    elements.status.textContent = text;
    elements.status.className = 'status ' + type;
}

function showError(message) {
    elements.authError.textContent = message;
    elements.authError.style.display = 'block';
}

function hideError() {
    elements.authError.style.display = 'none';
}

function showChat() {
    elements.authContainer.style.display = 'none';
    elements.chatContainer.style.display = 'flex';
}

function showAuth() {
    elements.authContainer.style.display = 'flex';
    elements.chatContainer.style.display = 'none';
}

function addMessage(role, content) {
    const div = document.createElement('div');
    div.className = `message ${role}`;
    div.innerHTML = formatContent(content);
    elements.messages.appendChild(div);
    elements.messages.scrollTop = elements.messages.scrollHeight;
}

function formatContent(content) {
    return content
        .replace(/```(\w*)\n([\s\S]*?)```/g, '<pre><code class="language-$1">$2</code></pre>')
        .replace(/`([^`]+)`/g, '<code>$1</code>')
        .replace(/\n/g, '<br>');
}

async function checkStatus() {
    try {
        const response = await fetch('/api/status');
        const data = await response.json();
        state.gatewayUrl = data.gateway_url;
        updateStatus(`Connected • v${data.version}`, 'connected');
        
        if (state.token) {
            showChat();
            connectWebSocket();
        } else {
            showAuth();
        }
    } catch (error) {
        updateStatus('Connection failed', 'error');
        showAuth();
    }
}

async function authorize(code, deviceName) {
    hideError();
    
    try {
        const response = await fetch('/api/auth', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                code: code,
                device_name: deviceName,
                device_type: 'web'
            })
        });
        
        const data = await response.json();
        
        if (data.success) {
            state.token = data.token;
            localStorage.setItem('nekoclaw_token', data.token);
            showChat();
            connectWebSocket();
        } else {
            showError(data.error || 'Authorization failed');
        }
    } catch (error) {
        showError('Network error: ' + error.message);
    }
}

function connectWebSocket() {
    if (!state.gatewayUrl) return;
    
    const wsUrl = state.gatewayUrl.replace('http', 'ws');
    state.ws = new WebSocket(wsUrl);
    
    state.ws.onopen = () => {
        updateStatus('Connected', 'connected');
        state.connected = true;
        
        state.ws.send(JSON.stringify({
            type: 'auth',
            token: state.token
        }));
    };
    
    state.ws.onmessage = (event) => {
        const data = JSON.parse(event.data);
        handleWebSocketMessage(data);
    };
    
    state.ws.onclose = () => {
        updateStatus('Disconnected', 'error');
        state.connected = false;
    };
    
    state.ws.onerror = () => {
        updateStatus('Connection error', 'error');
    };
}

function handleWebSocketMessage(data) {
    switch (data.type) {
        case 'chat_response':
            addMessage('assistant', data.content);
            break;
        case 'chat_stream':
            break;
        case 'error':
            addMessage('system', `Error: ${data.message}`);
            break;
        case 'unauthorized':
            showAuth();
            showError(data.message);
            break;
    }
}

function sendMessage(content) {
    if (!state.ws || !state.connected || !content.trim()) return;
    
    addMessage('user', content);
    
    state.ws.send(JSON.stringify({
        type: 'chat',
        content: content,
        session_id: 'main'
    }));
    
    elements.messageInput.value = '';
}

elements.authForm.addEventListener('submit', (e) => {
    e.preventDefault();
    const code = document.getElementById('code').value;
    const deviceName = document.getElementById('device-name').value;
    authorize(code, deviceName);
});

elements.sendBtn.addEventListener('click', () => {
    sendMessage(elements.messageInput.value);
});

elements.messageInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        sendMessage(elements.messageInput.value);
    }
});

checkStatus();
