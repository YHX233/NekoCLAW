/**
 * NekoCLAW Modern Web UI
 * Features: Smooth animations, modern interactions, responsive design
 */

// Application State
const state = {
    token: localStorage.getItem('nekoclaw_token'),
    gatewayUrl: null,
    ws: null,
    connected: false,
    currentSession: 'main',
    sessions: new Map([['main', { name: '当前对话', messages: [] }]]),
    isTyping: false,
    currentPage: 'chat',
    currentSettingsSection: 'general',
    settings: {
        model: 'gpt-4o',
        autoSave: true,
        contextLength: 10,
        theme: 'dark',
        fontSize: 16,
        language: 'zh-CN'
    },
    providers: [],
    models: [],
    isLoading: false
};

// DOM Elements Cache
const elements = {
    // Status
    status: document.getElementById('status'),
    statusDot: document.getElementById('status-dot'),
    
    // Navigation
    navMenu: document.getElementById('nav-menu'),
    navTabs: document.querySelectorAll('.nav-tab'),
    
    // Pages
    authContainer: document.getElementById('auth-container'),
    chatPage: document.getElementById('chat-page'),
    settingsPage: document.getElementById('settings-page'),
    
    // Auth
    authForm: document.getElementById('auth-form'),
    authError: document.getElementById('auth-error'),
    codeInput: document.getElementById('code'),
    deviceNameInput: document.getElementById('device-name'),
    
    // Chat
    messages: document.getElementById('messages'),
    messageInput: document.getElementById('message-input'),
    sendBtn: document.getElementById('send-btn'),
    sessionList: document.getElementById('session-list'),
    newChatBtn: document.getElementById('new-chat-btn'),
    
    // Settings Navigation
    settingsNavItems: document.querySelectorAll('.settings-nav-item'),
    settingsSections: document.querySelectorAll('.settings-section'),
    
    // Settings Form Elements
    settingModel: document.getElementById('setting-model'),
    settingAutoSave: document.getElementById('setting-auto-save'),
    settingContextLength: document.getElementById('setting-context-length'),
    settingFontSize: document.getElementById('setting-font-size'),
    providersList: document.getElementById('providers-list'),
    addProviderBtn: document.getElementById('add-provider-btn'),
    
    // About
    aboutGatewayStatus: document.getElementById('about-gateway-status'),
    aboutWsStatus: document.getElementById('about-ws-status'),
    aboutActiveSessions: document.getElementById('about-active-sessions')
};

// Utility Functions
const utils = {
    generateId: () => Math.random().toString(36).substring(2, 9),
    
    formatTime: () => {
        const now = new Date();
        return now.toLocaleTimeString('zh-CN', { 
            hour: '2-digit', 
            minute: '2-digit' 
        });
    },
    
    escapeHtml: (text) => {
        const div = document.createElement('div');
        div.textContent = text;
        return div.innerHTML;
    },
    
    autoResize: (textarea) => {
        textarea.style.height = 'auto';
        textarea.style.height = Math.min(textarea.scrollHeight, 200) + 'px';
    },
    
    debounce: (func, wait) => {
        let timeout;
        return function executedFunction(...args) {
            const later = () => {
                clearTimeout(timeout);
                func(...args);
            };
            clearTimeout(timeout);
            timeout = setTimeout(later, wait);
        };
    },
    
    // Show loading spinner
    showLoading: (element) => {
        element.classList.add('loading');
        state.isLoading = true;
    },
    
    hideLoading: (element) => {
        element.classList.remove('loading');
        state.isLoading = false;
    }
};

// Status Management
const statusManager = {
    update: (text, type = '') => {
        elements.status.textContent = text;
        elements.statusDot.className = 'status-indicator';
        
        if (type) {
            elements.statusDot.classList.add(type);
        }
        
        if (type === 'connected') {
            elements.statusDot.style.animation = 'pulse 2s infinite';
        } else {
            elements.statusDot.style.animation = 'none';
        }
    }
};

// Error Handling
const errorManager = {
    show: (message) => {
        const alertText = elements.authError.querySelector('.alert-text');
        alertText.textContent = message;
        elements.authError.style.display = 'flex';
        
        setTimeout(() => {
            errorManager.hide();
        }, 5000);
    },
    
    hide: () => {
        elements.authError.style.display = 'none';
    },
    
    showToast: (message, type = 'info') => {
        const toast = document.createElement('div');
        toast.className = `toast toast-${type}`;
        toast.textContent = message;
        document.body.appendChild(toast);
        
        setTimeout(() => {
            toast.classList.add('show');
        }, 100);
        
        setTimeout(() => {
            toast.classList.remove('show');
            setTimeout(() => toast.remove(), 300);
        }, 3000);
    }
};

// Navigation Management
const navigationManager = {
    init: () => {
        // Main navigation tabs
        elements.navTabs.forEach(tab => {
            tab.addEventListener('click', () => {
                const page = tab.dataset.page;
                navigationManager.switchPage(page);
            });
        });
        
        // Settings navigation
        elements.settingsNavItems.forEach(item => {
            item.addEventListener('click', () => {
                const section = item.dataset.section;
                navigationManager.switchSettingsSection(section);
            });
        });
    },
    
    switchPage: (page) => {
        state.currentPage = page;
        
        // Update nav tabs
        elements.navTabs.forEach(tab => {
            tab.classList.toggle('active', tab.dataset.page === page);
        });
        
        // Show/hide pages
        elements.chatPage.style.display = page === 'chat' ? 'flex' : 'none';
        elements.settingsPage.style.display = page === 'settings' ? 'flex' : 'none';
        
        // Update about page info if switching to settings
        if (page === 'settings') {
            settingsManager.updateAboutInfo();
        }
    },
    
    switchSettingsSection: (section) => {
        state.currentSettingsSection = section;
        
        // Update nav items
        elements.settingsNavItems.forEach(item => {
            item.classList.toggle('active', item.dataset.section === section);
        });
        
        // Show/hide sections
        elements.settingsSections.forEach(sec => {
            sec.style.display = sec.id === `settings-${section}` ? 'block' : 'none';
        });
    }
};

// View Management
const viewManager = {
    showChat: () => {
        elements.authContainer.style.display = 'none';
        elements.navMenu.style.display = 'flex';
        elements.chatPage.style.display = 'flex';
        elements.settingsPage.style.display = 'none';
        
        setTimeout(() => {
            elements.messageInput.focus();
        }, 300);
    },
    
    showAuth: () => {
        elements.chatPage.style.display = 'none';
        elements.settingsPage.style.display = 'none';
        elements.navMenu.style.display = 'none';
        elements.authContainer.style.display = 'flex';
        
        state.token = null;
        localStorage.removeItem('nekoclaw_token');
    }
};

// API Client
const apiClient = {
    get: async (endpoint) => {
        try {
            const response = await fetch(`/api${endpoint}`);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            return await response.json();
        } catch (error) {
            console.error(`API GET ${endpoint} failed:`, error);
            throw error;
        }
    },
    
    post: async (endpoint, data) => {
        try {
            const response = await fetch(`/api${endpoint}`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(data)
            });
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            return await response.json();
        } catch (error) {
            console.error(`API POST ${endpoint} failed:`, error);
            throw error;
        }
    },
    
    delete: async (endpoint) => {
        try {
            const response = await fetch(`/api${endpoint}`, {
                method: 'DELETE'
            });
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            return await response.json();
        } catch (error) {
            console.error(`API DELETE ${endpoint} failed:`, error);
            throw error;
        }
    }
};

// Settings Management
const settingsManager = {
    init: async () => {
        // Load settings from server
        await settingsManager.loadSettings();
        
        // Load providers from server
        await settingsManager.loadProviders();
        
        // Load models from server
        await settingsManager.loadModels();
        
        // Apply settings to UI
        settingsManager.applySettings();
        
        // Bind events
        settingsManager.bindEvents();
    },
    
    loadSettings: async () => {
        try {
            const data = await apiClient.get('/settings');
            state.settings = { ...state.settings, ...data };
        } catch (error) {
            console.error('Failed to load settings:', error);
            // Use localStorage as fallback
            const savedSettings = localStorage.getItem('nekoclaw_settings');
            if (savedSettings) {
                state.settings = { ...state.settings, ...JSON.parse(savedSettings) };
            }
        }
    },
    
    saveSettings: async () => {
        try {
            // Save to server
            await apiClient.post('/settings', state.settings);
            // Also save to localStorage as backup
            localStorage.setItem('nekoclaw_settings', JSON.stringify(state.settings));
            errorManager.showToast('设置已保存', 'success');
        } catch (error) {
            console.error('Failed to save settings:', error);
            // Fallback to localStorage only
            localStorage.setItem('nekoclaw_settings', JSON.stringify(state.settings));
            errorManager.showToast('设置已保存到本地', 'info');
        }
    },
    
    loadProviders: async () => {
        try {
            const data = await apiClient.get('/providers');
            state.providers = data.providers || [];
            settingsManager.renderProviders();
        } catch (error) {
            console.error('Failed to load providers:', error);
            // Use default providers
            state.providers = [
                { name: 'OpenAI', id: 'openai', icon: 'O', models: ['gpt-4o'], default_model: 'gpt-4o', active: true, configured: true },
                { name: 'Anthropic', id: 'anthropic', icon: 'A', models: ['claude-3-5-sonnet'], default_model: 'claude-3-5-sonnet', active: false, configured: false },
                { name: 'DeepSeek', id: 'deepseek', icon: 'D', models: ['deepseek-chat'], default_model: 'deepseek-chat', active: false, configured: false }
            ];
            settingsManager.renderProviders();
        }
    },
    
    loadModels: async () => {
        try {
            const data = await apiClient.get('/models');
            state.models = data.models || [];
            settingsManager.renderModelOptions();
        } catch (error) {
            console.error('Failed to load models:', error);
            // Use default models
            state.models = [
                { id: 'gpt-4o', name: 'GPT-4o', provider: 'openai' },
                { id: 'gpt-4-turbo', name: 'GPT-4 Turbo', provider: 'openai' },
                { id: 'claude-3-5-sonnet-20241022', name: 'Claude 3.5 Sonnet', provider: 'anthropic' },
                { id: 'deepseek-chat', name: 'DeepSeek Chat', provider: 'deepseek' }
            ];
            settingsManager.renderModelOptions();
        }
    },
    
    bindEvents: () => {
        // Model setting
        elements.settingModel?.addEventListener('change', (e) => {
            state.settings.model = e.target.value;
            settingsManager.saveSettings();
        });
        
        // Auto save setting
        elements.settingAutoSave?.addEventListener('change', (e) => {
            state.settings.autoSave = e.target.checked;
            settingsManager.saveSettings();
        });
        
        // Context length setting
        elements.settingContextLength?.addEventListener('change', (e) => {
            state.settings.contextLength = parseInt(e.target.value);
            settingsManager.saveSettings();
        });
        
        // Font size setting
        elements.settingFontSize?.addEventListener('input', (e) => {
            state.settings.fontSize = parseInt(e.target.value);
            settingsManager.applyFontSize();
            settingsManager.saveSettings();
        });
        
        // Theme setting
        document.querySelectorAll('input[name="theme"]').forEach(radio => {
            radio.addEventListener('change', (e) => {
                state.settings.theme = e.target.value;
                settingsManager.applyTheme();
                settingsManager.saveSettings();
            });
        });
        
        // Add provider button
        elements.addProviderBtn?.addEventListener('click', settingsManager.addProvider);
        
        // Add custom provider button
        document.getElementById('add-custom-provider-btn')?.addEventListener('click', settingsManager.addCustomProvider);
    },
    
    applySettings: () => {
        // Apply to form elements
        if (elements.settingModel) elements.settingModel.value = state.settings.model;
        if (elements.settingAutoSave) elements.settingAutoSave.checked = state.settings.autoSave;
        if (elements.settingContextLength) elements.settingContextLength.value = state.settings.contextLength;
        if (elements.settingFontSize) elements.settingFontSize.value = state.settings.fontSize;
        
        // Apply theme
        const themeRadio = document.querySelector(`input[name="theme"][value="${state.settings.theme}"]`);
        if (themeRadio) themeRadio.checked = true;
        
        settingsManager.applyTheme();
        settingsManager.applyFontSize();
    },
    
    applyTheme: () => {
        const theme = state.settings.theme;
        const systemDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
        const isDark = theme === 'dark' || (theme === 'auto' && systemDark);
        
        document.documentElement.setAttribute('data-theme', isDark ? 'dark' : 'light');
        
        // Update CSS variables for theme
        if (isDark) {
            document.documentElement.style.setProperty('--bg-primary', '#0f0f23');
            document.documentElement.style.setProperty('--bg-secondary', '#1a1a2e');
            document.documentElement.style.setProperty('--bg-tertiary', '#252542');
            document.documentElement.style.setProperty('--text-primary', '#f8fafc');
            document.documentElement.style.setProperty('--text-secondary', '#94a3b8');
        } else {
            document.documentElement.style.setProperty('--bg-primary', '#ffffff');
            document.documentElement.style.setProperty('--bg-secondary', '#f8fafc');
            document.documentElement.style.setProperty('--bg-tertiary', '#f1f5f9');
            document.documentElement.style.setProperty('--text-primary', '#0f172a');
            document.documentElement.style.setProperty('--text-secondary', '#475569');
        }
    },
    
    applyFontSize: () => {
        document.documentElement.style.fontSize = `${state.settings.fontSize}px`;
    },
    
    renderModelOptions: () => {
        if (!elements.settingModel) return;
        
        // Group models by provider
        const modelsByProvider = {};
        state.models.forEach(model => {
            if (!modelsByProvider[model.provider]) {
                modelsByProvider[model.provider] = [];
            }
            modelsByProvider[model.provider].push(model);
        });
        
        // Build options HTML
        let html = '';
        for (const [provider, models] of Object.entries(modelsByProvider)) {
            html += `<optgroup label="${settingsManager.getProviderName(provider)}">`;
            models.forEach(model => {
                html += `<option value="${model.id}">${model.name}</option>`;
            });
            html += '</optgroup>';
        }
        
        elements.settingModel.innerHTML = html;
        elements.settingModel.value = state.settings.model;
    },
    
    getProviderName: (id) => {
        const names = {
            'openai': 'OpenAI',
            'anthropic': 'Anthropic',
            'deepseek': 'DeepSeek',
            'gemini': 'Google Gemini',
            'openrouter': 'OpenRouter'
        };
        return names[id] || id;
    },
    
    renderProviders: () => {
        if (!elements.providersList) return;
        
        if (state.providers.length === 0) {
            elements.providersList.innerHTML = '<p class="settings-desc">暂无配置的提供商</p>';
            return;
        }
        
        elements.providersList.innerHTML = state.providers.map(provider => `
            <div class="provider-item ${provider.active ? 'active' : ''}">
                <div class="provider-info">
                    <div class="provider-icon">${provider.icon || provider.name.charAt(0)}</div>
                    <div class="provider-details">
                        <h4>${provider.name}</h4>
                        <p>${provider.configured ? provider.default_model : '未配置'}</p>
                    </div>
                </div>
                <div class="provider-status">
                    <span class="status-badge ${provider.active ? 'active' : (provider.configured ? 'configured' : 'inactive')}">
                        ${provider.active ? '活跃' : (provider.configured ? '已配置' : '未配置')}
                    </span>
                    ${!provider.active && provider.configured ? 
                        `<button class="btn btn-sm btn-secondary" onclick="settingsManager.activateProvider('${provider.id}')">激活</button>` : ''}
                    ${provider.configured && provider.id !== 'openai' ? 
                        `<button class="btn btn-sm btn-danger" onclick="settingsManager.deleteProvider('${provider.id}')">删除</button>` : ''}
                </div>
            </div>
        `).join('');
    },
    
    activateProvider: async (id) => {
        // Update local state
        state.providers.forEach(p => p.active = (p.id === id));
        settingsManager.renderProviders();
        
        // Update default model
        const provider = state.providers.find(p => p.id === id);
        if (provider) {
            state.settings.model = provider.default_model;
            if (elements.settingModel) {
                elements.settingModel.value = provider.default_model;
            }
            await settingsManager.saveSettings();
        }
        
        errorManager.showToast(`已切换到 ${provider?.name || id}`, 'success');
    },
    
    deleteProvider: async (id) => {
        if (!confirm('确定要删除此提供商吗？')) return;
        
        try {
            await apiClient.delete(`/providers/${id}`);
            state.providers = state.providers.filter(p => p.id !== id);
            settingsManager.renderProviders();
            errorManager.showToast('提供商已删除', 'success');
        } catch (error) {
            console.error('Failed to delete provider:', error);
            errorManager.showToast('删除失败', 'error');
        }
    },
    
    addProvider: async () => {
        const id = document.getElementById('new-provider-name')?.value;
        const apiKey = document.getElementById('new-provider-key')?.value;
        const model = document.getElementById('new-provider-model')?.value;
        
        if (!id || !apiKey) {
            errorManager.showToast('请填写提供商名称和 API Key', 'error');
            return;
        }
        
        try {
            const result = await apiClient.post('/providers', {
                id,
                api_key: apiKey,
                default_model: model,
                provider_type: 'preset'
            });
            
            if (result.success) {
                // Reload providers
                await settingsManager.loadProviders();
                errorManager.showToast('提供商添加成功', 'success');
                
                // Clear form
                document.getElementById('new-provider-key').value = '';
                document.getElementById('new-provider-model').value = '';
            }
        } catch (error) {
            console.error('Failed to add provider:', error);
            errorManager.showToast('添加失败', 'error');
        }
    },
    
    addCustomProvider: async () => {
        const name = document.getElementById('custom-provider-name')?.value?.trim();
        const id = document.getElementById('custom-provider-id')?.value?.trim();
        const baseUrl = document.getElementById('custom-provider-url')?.value?.trim();
        const apiKey = document.getElementById('custom-provider-key')?.value?.trim();
        const model = document.getElementById('custom-provider-model')?.value?.trim();
        const modelsText = document.getElementById('custom-provider-models')?.value?.trim();
        
        if (!name || !id || !baseUrl || !apiKey || !model) {
            errorManager.showToast('请填写所有必填字段', 'error');
            return;
        }
        
        // Validate ID format (alphanumeric and hyphens only)
        if (!/^[a-z0-9-]+$/.test(id)) {
            errorManager.showToast('提供商 ID 只能包含小写字母、数字和连字符', 'error');
            return;
        }
        
        // Parse models list
        const models = modelsText ? modelsText.split('\n').map(m => m.trim()).filter(m => m) : [model];
        
        try {
            const result = await apiClient.post('/providers', {
                id,
                api_key: apiKey,
                default_model: model,
                base_url: baseUrl,
                display_name: name,
                provider_type: 'custom',
                models
            });
            
            if (result.success) {
                // Reload providers
                await settingsManager.loadProviders();
                errorManager.showToast('自定义提供商添加成功', 'success');
                
                // Clear form
                document.getElementById('custom-provider-name').value = '';
                document.getElementById('custom-provider-id').value = '';
                document.getElementById('custom-provider-url').value = '';
                document.getElementById('custom-provider-key').value = '';
                document.getElementById('custom-provider-model').value = '';
                document.getElementById('custom-provider-models').value = '';
            }
        } catch (error) {
            console.error('Failed to add custom provider:', error);
            errorManager.showToast('添加失败: ' + error.message, 'error');
        }
    },
    
    updateAboutInfo: () => {
        if (elements.aboutGatewayStatus) {
            elements.aboutGatewayStatus.textContent = state.connected ? '运行中' : '未连接';
            elements.aboutGatewayStatus.className = 'about-info-value ' + (state.connected ? 'status-success' : 'status-error');
        }
        if (elements.aboutWsStatus) {
            elements.aboutWsStatus.textContent = state.connected ? '已连接' : '未连接';
            elements.aboutWsStatus.className = 'about-info-value ' + (state.connected ? 'status-success' : 'status-error');
        }
        if (elements.aboutActiveSessions) {
            elements.aboutActiveSessions.textContent = state.sessions.size;
        }
    }
};

// Message Management
const messageManager = {
    createMessageElement: (role, content, timestamp) => {
        const messageDiv = document.createElement('div');
        messageDiv.className = `message ${role}`;
        
        const avatar = document.createElement('div');
        avatar.className = 'message-avatar';
        avatar.textContent = role === 'user' ? 'U' : 'AI';
        
        const contentDiv = document.createElement('div');
        contentDiv.className = 'message-content';
        
        const bubble = document.createElement('div');
        bubble.className = 'message-bubble';
        bubble.innerHTML = messageManager.formatContent(content);
        
        const time = document.createElement('div');
        time.className = 'message-time';
        time.textContent = timestamp || utils.formatTime();
        
        contentDiv.appendChild(bubble);
        contentDiv.appendChild(time);
        
        messageDiv.appendChild(avatar);
        messageDiv.appendChild(contentDiv);
        
        return messageDiv;
    },
    
    add: (role, content) => {
        const timestamp = utils.formatTime();
        const messageEl = messageManager.createMessageElement(role, content, timestamp);
        
        const welcomeMsg = elements.messages.querySelector('.welcome-message');
        if (welcomeMsg) {
            welcomeMsg.remove();
        }
        
        elements.messages.appendChild(messageEl);
        messageManager.scrollToBottom();
        
        const session = state.sessions.get(state.currentSession);
        if (session) {
            session.messages.push({ role, content, timestamp });
        }
        
        return messageEl;
    },
    
    formatContent: (content) => {
        let formatted = utils.escapeHtml(content);
        
        formatted = formatted.replace(
            /```(\w*)\n([\s\S]*?)```/g, 
            '<pre><code class="language-$1">$2</code></pre>'
        );
        
        formatted = formatted.replace(
            /`([^`]+)`/g, 
            '<code>$1</code>'
        );
        
        formatted = formatted.replace(
            /\*\*([^*]+)\*\*/g, 
            '<strong>$1</strong>'
        );
        
        formatted = formatted.replace(
            /\*([^*]+)\*/g, 
            '<em>$1</em>'
        );
        
        formatted = formatted.replace(/\n/g, '<br>');
        
        return formatted;
    },
    
    scrollToBottom: () => {
        elements.messages.scrollTo({
            top: elements.messages.scrollHeight,
            behavior: 'smooth'
        });
    },
    
    showTyping: () => {
        if (state.isTyping) return;
        state.isTyping = true;
        
        const typingDiv = document.createElement('div');
        typingDiv.className = 'message assistant typing';
        typingDiv.id = 'typing-indicator';
        
        typingDiv.innerHTML = `
            <div class="message-avatar">AI</div>
            <div class="message-content">
                <div class="message-bubble">
                    <div class="typing-indicator">
                        <span></span>
                        <span></span>
                        <span></span>
                    </div>
                </div>
            </div>
        `;
        
        elements.messages.appendChild(typingDiv);
        messageManager.scrollToBottom();
    },
    
    hideTyping: () => {
        state.isTyping = false;
        const typingIndicator = document.getElementById('typing-indicator');
        if (typingIndicator) {
            typingIndicator.remove();
        }
    },
    
    clear: () => {
        elements.messages.innerHTML = `
            <div class="welcome-message">
                <div class="welcome-icon">
                    <svg width="64" height="64" viewBox="0 0 64 64" fill="none">
                        <rect width="64" height="64" rx="16" fill="url(#welcome-gradient)"/>
                        <path d="M20 24c0-2 2-4 4-4s4 2 4 4-2 4-4 4-4-2-4-4zm16 0c0-2 2-4 4-4s4 2 4 4-2 4-4 4-4-2-4-4z" fill="white"/>
                        <path d="M16 36c4 6 10 10 16 10s12-4 16-10" stroke="white" stroke-width="3" stroke-linecap="round"/>
                        <defs>
                            <linearGradient id="welcome-gradient" x1="0" y1="0" x2="64" y2="64">
                                <stop stop-color="#667eea"/>
                                <stop offset="1" stop-color="#764ba2"/>
                            </linearGradient>
                        </defs>
                    </svg>
                </div>
                <h2 class="welcome-title">NekoCLAW 已就绪</h2>
                <p class="welcome-desc">开始你的对话，我会尽力帮助你</p>
            </div>
        `;
        
        const session = state.sessions.get(state.currentSession);
        if (session) {
            session.messages = [];
        }
    }
};

// Session Management
const sessionManager = {
    create: () => {
        const id = utils.generateId();
        const session = {
            name: `新对话 ${state.sessions.size}`,
            messages: []
        };
        state.sessions.set(id, session);
        state.currentSession = id;
        
        sessionManager.renderList();
        messageManager.clear();
        
        return id;
    },
    
    switch: (id) => {
        if (!state.sessions.has(id)) return;
        
        state.currentSession = id;
        sessionManager.renderList();
        
        const session = state.sessions.get(id);
        messageManager.clear();
        session.messages.forEach(msg => {
            messageManager.add(msg.role, msg.content);
        });
    },
    
    renderList: () => {
        elements.sessionList.innerHTML = '';
        
        state.sessions.forEach((session, id) => {
            const item = document.createElement('div');
            item.className = `session-item ${id === state.currentSession ? 'active' : ''}`;
            item.innerHTML = `
                <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
                    <path d="M14 10a2 2 0 01-2 2H6l-4 2V4a2 2 0 012-2h8a2 2 0 012 2v6z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>
                </svg>
                <span class="session-name">${session.name}</span>
            `;
            item.addEventListener('click', () => sessionManager.switch(id));
            elements.sessionList.appendChild(item);
        });
    }
};

// WebSocket Management
const wsManager = {
    connect: () => {
        if (!state.wsUrl) return;
        
        state.ws = new WebSocket(state.wsUrl);
        
        state.ws.onopen = () => {
            statusManager.update('已连接', 'connected');
            state.connected = true;
            
            state.ws.send(JSON.stringify({
                type: 'auth',
                code: state.token,
                device_name: 'Web Browser',
                device_type: 'web'
            }));
        };
        
        state.ws.onmessage = (event) => {
            try {
                const data = JSON.parse(event.data);
                wsManager.handleMessage(data);
            } catch (error) {
                console.error('Failed to parse message:', error);
            }
        };
        
        state.ws.onclose = () => {
            statusManager.update('已断开', 'error');
            state.connected = false;
            messageManager.hideTyping();
        };
        
        state.ws.onerror = () => {
            statusManager.update('连接错误', 'error');
            state.connected = false;
        };
    },
    
    handleMessage: (data) => {
        switch (data.type) {
            case 'chat_response':
                messageManager.hideTyping();
                messageManager.add('assistant', data.content);
                break;
                
            case 'chat_stream':
                break;
                
            case 'error':
                messageManager.hideTyping();
                messageManager.add('system', `错误: ${data.message}`);
                break;
                
            case 'unauthorized':
                messageManager.hideTyping();
                viewManager.showAuth();
                errorManager.show(data.message);
                break;
        }
    },
    
    send: (content) => {
        if (!state.ws || !state.connected || !content.trim()) return false;
        
        state.ws.send(JSON.stringify({
            type: 'chat',
            content: content,
            session_id: state.currentSession
        }));
        
        return true;
    }
};

// API Functions
const api = {
    checkStatus: async () => {
        try {
            const response = await fetch('/api/status');
            const text = await response.text();
            
            if (!text) {
                throw new Error('Empty response');
            }
            
            const data = JSON.parse(text);
            state.gatewayUrl = data.gateway_url;
            state.wsUrl = data.ws_url || state.gatewayUrl.replace('http', 'ws');
            
            statusManager.update(`已连接 • v${data.version}`, 'connected');
            
            if (state.token) {
                viewManager.showChat();
                wsManager.connect();
            } else {
                viewManager.showAuth();
            }
        } catch (error) {
            console.error('Status check failed:', error);
            statusManager.update('连接失败: ' + error.message, 'error');
            viewManager.showAuth();
        }
    },
    
    authorize: async (code, deviceName) => {
        errorManager.hide();
        
        const requestBody = {
            code: code,
            device_name: deviceName,
            device_type: 'web'
        };
        
        try {
            const response = await fetch('/api/auth', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(requestBody)
            });
            
            const text = await response.text();
            
            if (!text) {
                throw new Error('Empty response');
            }
            
            const data = JSON.parse(text);
            
            if (data.success) {
                state.token = data.token;
                localStorage.setItem('nekoclaw_token', data.token);
                viewManager.showChat();
                wsManager.connect();
            } else {
                errorManager.show(data.error || '授权失败');
            }
        } catch (error) {
            errorManager.show('网络错误: ' + error.message);
        }
    }
};

// Event Listeners
elements.authForm.addEventListener('submit', (e) => {
    e.preventDefault();
    const code = elements.codeInput.value.trim();
    const deviceName = elements.deviceNameInput.value.trim() || 'Web Browser';
    
    if (code) {
        api.authorize(code, deviceName);
    }
});

elements.sendBtn.addEventListener('click', () => {
    const content = elements.messageInput.value.trim();
    
    if (content) {
        messageManager.add('user', content);
        elements.messageInput.value = '';
        elements.messageInput.style.height = 'auto';
        
        messageManager.showTyping();
        wsManager.send(content);
    }
});

elements.messageInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        elements.sendBtn.click();
    }
});

elements.messageInput.addEventListener('input', () => {
    utils.autoResize(elements.messageInput);
});

elements.newChatBtn.addEventListener('click', () => {
    sessionManager.create();
});

// Listen for system theme changes
window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (e) => {
    if (state.settings.theme === 'auto') {
        settingsManager.applyTheme();
    }
});

// Initialize
navigationManager.init();
settingsManager.init();
api.checkStatus();
