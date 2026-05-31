document.addEventListener('DOMContentLoaded', () => {
    const token = localStorage.getItem('jwt_token');
    if (!token) {
        window.location.href = '/static/index.html';
        return;
    }

    document.getElementById('user-name').textContent = `Olá, ${localStorage.getItem('user_name')}`;

    document.getElementById('btn-logout').addEventListener('click', () => {
        localStorage.clear();
        window.location.href = '/static/index.html';
    });

    const smokerCheckbox = document.getElementById('smoker');
    const yearsSmokingDiv = document.getElementById('div-years-smoking');
    
    smokerCheckbox.addEventListener('change', (e) => {
        if (e.target.checked) {
            yearsSmokingDiv.classList.remove('hidden');
            document.getElementById('years-smoking').required = true;
        } else {
            yearsSmokingDiv.classList.add('hidden');
            document.getElementById('years-smoking').required = false;
            document.getElementById('years-smoking').value = '';
        }
    });

    let chartBmiInstance = null;
    let chartLifeInstance = null;

    async function loadRecords() {
        try {
            const res = await fetch('/api/health/records', {
                headers: { 'Authorization': `Bearer ${token}` }
            });
            
            if (res.status === 401) {
                localStorage.clear();
                window.location.href = '/static/index.html';
                return;
            }

            const data = await res.json();
            if (data.length === 0) return;

            const records = data.map(item => item.record); 
            const lastRecordResponse = data[data.length - 1]; 

            updateCharts(records);
            displayRecommendations(lastRecordResponse.recommendations);
            displayTrends(lastRecordResponse.trends);

        } catch (err) {
            console.error('Erro ao carregar registros', err);
        }
    }

    function updateCharts(records) {
        const labels = records.map(r => new Date(r.created_at).toLocaleDateString('pt-BR'));
        const dataBmi = records.map(r => r.bmi.toFixed(2));
        const dataLife = records.map(r => r.estimated_life_expectancy.toFixed(1));

        const ctxBmi = document.getElementById('chartBmi').getContext('2d');
        if (chartBmiInstance) chartBmiInstance.destroy();
        chartBmiInstance = new Chart(ctxBmi, {
            type: 'line',
            data: {
                labels,
                datasets: [{
                    label: 'IMC',
                    data: dataBmi,
                    borderColor: 'rgb(59, 130, 246)',
                    tension: 0.1
                }]
            }
        });

        const ctxLife = document.getElementById('chartLife').getContext('2d');
        if (chartLifeInstance) chartLifeInstance.destroy();
        chartLifeInstance = new Chart(ctxLife, {
            type: 'bar',
            data: {
                labels,
                datasets: [{
                    label: 'Expectativa de Vida (Anos)',
                    data: dataLife,
                    backgroundColor: 'rgb(34, 197, 94)'
                }]
            },
            options: {
                scales: { y: { min: 40, max: 120 } }
            }
        });
    }

    function displayRecommendations(recommendations) {
        const recommendationsList = document.getElementById('recommendations-list');
        recommendationsList.innerHTML = '';
        if (recommendations && recommendations.length > 0) {
            recommendations.forEach(rec => {
                const li = document.createElement('li');
                li.textContent = rec;
                recommendationsList.appendChild(li);
            });
        } else {
            const li = document.createElement('li');
            li.textContent = 'Nenhuma recomendação específica no momento.';
            recommendationsList.appendChild(li);
        }
    }

    function displayTrends(trends) {
        const trendsList = document.getElementById('trends-list');
        trendsList.innerHTML = '';
        if (trends && trends.length > 0) {
            trends.forEach(trend => {
                const li = document.createElement('li');
                li.textContent = trend;
                trendsList.appendChild(li);
            });
        } else {
            const li = document.createElement('li');
            li.textContent = 'Não há dados suficientes para análise de tendências.';
            trendsList.appendChild(li);
        }
    }

    document.getElementById('form-record').addEventListener('submit', async (e) => {
        e.preventDefault();
        
        const payload = {
            age: parseInt(document.getElementById('age').value),
            weight: parseFloat(document.getElementById('weight').value),
            height: parseFloat(document.getElementById('height').value),
            smoker: document.getElementById('smoker').checked,
            years_smoking: document.getElementById('smoker').checked ? parseInt(document.getElementById('years-smoking').value) : 0,
            exercises: document.getElementById('exercises').checked
        };

        try {
            const res = await fetch('/api/health/records', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    'Authorization': `Bearer ${token}`
                },
                body: JSON.stringify(payload)
            });

            if (res.ok) {
                document.getElementById('record-msg').textContent = 'Registro salvo com sucesso!';
                document.getElementById('record-msg').className = 'mt-2 text-sm text-center text-green-600';
                e.target.reset();
                smokerCheckbox.dispatchEvent(new Event('change'));
                loadRecords();
            } else {
                throw new Error('Erro ao salvar');
            }
        } catch (err) {
            document.getElementById('record-msg').textContent = 'Erro ao salvar registro.';
            document.getElementById('record-msg').className = 'mt-2 text-sm text-center text-red-600';
        }
    });

    loadRecords();
});

// Funções de Perfil (Globais para o HTML acessar)
function openProfileModal() {
    const name = localStorage.getItem('user_name');
    document.getElementById('profile-name').value = name;
    document.getElementById('profile-modal').classList.remove('hidden');
}

function closeProfileModal() {
    document.getElementById('profile-modal').classList.add('hidden');
}

async function deleteAccount() {
    if (!confirm('Tem certeza que deseja excluir sua conta? Todos os seus dados serão apagados permanentemente.')) return;

    const token = localStorage.getItem('jwt_token');
    const userId = localStorage.getItem('user_id');

    try {
        const response = await fetch(`/api/auth/users/${userId}`, {
            method: 'DELETE',
            headers: {
                'Authorization': `Bearer ${token}`
            }
        });

        if (response.ok) {
            alert('Conta excluída com sucesso.');
            localStorage.clear();
            window.location.href = 'index.html';
        } else {
            alert('Erro ao excluir conta.');
        }
    } catch (error) {
        alert('Erro de conexão.');
    }
}

document.getElementById('profile-form').addEventListener('submit', async (e) => {
    e.preventDefault();
    const token = localStorage.getItem('jwt_token');
    const userId = localStorage.getItem('user_id');
    const name = document.getElementById('profile-name').value;
    const email = document.getElementById('profile-email').value;

    const updateData = { name };
    if (email) updateData.email = email;

    try {
        const response = await fetch(`/api/auth/users/${userId}`, {
            method: 'PUT',
            headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token}`
            },
            body: JSON.stringify(updateData)
        });

        if (response.ok) {
            const user = await response.json();
            localStorage.setItem('user_name', user.name);
            document.getElementById('user-name').textContent = `Olá, ${user.name}`;
            alert('Perfil atualizado com sucesso!');
            closeProfileModal();
        } else {
            alert('Erro ao atualizar perfil.');
        }
    } catch (error) {
        alert('Erro de conexão.');
    }
});
