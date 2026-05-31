document.addEventListener('DOMContentLoaded', () => {
    const token = localStorage.getItem('jwt_token');
    const role = localStorage.getItem('user_role');
    if (token) {
        if (role === 'admin') {
            window.location.href = '/static/admin.html';
        } else {
            window.location.href = '/static/dashboard.html';
        }
    }

    const tabLogin = document.getElementById('tab-login');
    const tabRegister = document.getElementById('tab-register');
    const formLogin = document.getElementById('form-login');
    const formRegister = document.getElementById('form-register');
    const msgDiv = document.getElementById('message');

    tabLogin.addEventListener('click', () => {
        formLogin.classList.remove('hidden');
        formRegister.classList.add('hidden');
        tabLogin.classList.replace('bg-gray-200', 'bg-blue-500');
        tabLogin.classList.replace('text-gray-700', 'text-white');
        tabRegister.classList.replace('bg-blue-500', 'bg-gray-200');
        tabRegister.classList.replace('text-white', 'text-gray-700');
        msgDiv.classList.add('hidden');
    });

    tabRegister.addEventListener('click', () => {
        formRegister.classList.remove('hidden');
        formLogin.classList.add('hidden');
        tabRegister.classList.replace('bg-gray-200', 'bg-blue-500');
        tabRegister.classList.replace('text-gray-700', 'text-white');
        tabLogin.classList.replace('bg-blue-500', 'bg-gray-200');
        tabLogin.classList.replace('text-white', 'text-gray-700');
        msgDiv.classList.add('hidden');
    });

    function showMessage(text, isError = false) {
        msgDiv.textContent = text;
        msgDiv.className = `mt-4 text-center text-sm font-medium ${isError ? 'text-red-600' : 'text-green-600'}`;
        msgDiv.classList.remove('hidden');
    }

    formLogin.addEventListener('submit', async (e) => {
        e.preventDefault();
        const email = document.getElementById('login-email').value;
        const password = document.getElementById('login-password').value;

        try {
            const res = await fetch('/api/auth/login', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ email, password })
            });
            const data = await res.json();
            
            if (res.ok) {
                localStorage.setItem('jwt_token', data.token);
                localStorage.setItem('user_name', data.name);
                localStorage.setItem('user_role', data.role);
                localStorage.setItem('user_id', data.user_id);

                if (data.role === 'admin') {
                    window.location.href = '/static/admin.html';
                } else {
                    window.location.href = '/static/dashboard.html';
                }
            } else {
                showMessage(data.error || 'Erro no login', true);
            }
        } catch (err) {
            showMessage('Erro de conexão', true);
        }
    });

    formRegister.addEventListener('submit', async (e) => {
        e.preventDefault();
        const name = document.getElementById('reg-name').value;
        const email = document.getElementById('reg-email').value;
        const password = document.getElementById('reg-password').value;

        try {
            const res = await fetch('/api/auth/register', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ name, email, password })
            });
            const data = await res.json();
            
            if (res.ok) {
                showMessage('Cadastro realizado! Faça login.');
                setTimeout(() => tabLogin.click(), 2000);
            } else {
                showMessage(data.error || 'Erro no cadastro', true);
            }
        } catch (err) {
            showMessage('Erro de conexão', true);
        }
    });
});
