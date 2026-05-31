// Verificar autenticação e role
const token = localStorage.getItem('jwt_token');
const userRole = localStorage.getItem('user_role');

if (!token || userRole !== 'admin') {
    window.location.href = 'index.html';
}

document.getElementById('admin-name').textContent = localStorage.getItem('user_name');

async function loadUsers() {
    try {
        const response = await fetch('/api/auth/users', {
            headers: {
                'Authorization': `Bearer ${token}`
            }
        });

        if (!response.ok) throw new Error('Falha ao carregar usuários');

        const users = await response.ok ? await response.json() : [];
        const tableBody = document.getElementById('users-table-body');
        document.getElementById('user-count').textContent = users.length;
        
        tableBody.innerHTML = '';
        users.forEach(user => {
            const row = document.createElement('tr');
            row.innerHTML = `
                <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${user.name}</td>
                <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${user.email}</td>
                <td class="px-6 py-4 whitespace-nowrap">
                    <span class="px-2 inline-flex text-xs leading-5 font-semibold rounded-full ${user.role === 'admin' ? 'bg-purple-100 text-purple-800' : 'bg-green-100 text-green-800'}">
                        ${user.role}
                    </span>
                </td>
                <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                    ${new Date(user.created_at).toLocaleDateString()}
                </td>
                <td class="px-6 py-4 whitespace-nowrap text-right text-sm font-medium">
                    <button onclick="openEditModal('${user.id}', '${user.name}', '${user.email}', '${user.role}')" class="text-indigo-600 hover:text-indigo-900 mr-4">
                        <i class="fas fa-edit"></i>
                    </button>
                    <button onclick="deleteUser('${user.id}')" class="text-red-600 hover:text-red-900">
                        <i class="fas fa-trash"></i>
                    </button>
                </td>
            `;
            tableBody.appendChild(row);
        });
    } catch (error) {
        console.error('Erro:', error);
        alert('Erro ao carregar usuários');
    }
}

async function deleteUser(id) {
    if (!confirm('Tem certeza que deseja excluir este usuário? Esta ação não pode ser desfeita.')) return;

    try {
        const response = await fetch(`/api/auth/users/${id}`, {
            method: 'DELETE',
            headers: {
                'Authorization': `Bearer ${token}`
            }
        });

        if (response.ok) {
            alert('Usuário excluído com sucesso!');
            loadUsers();
        } else {
            const data = await response.json();
            alert(`Erro: ${data.error}`);
        }
    } catch (error) {
        console.error('Erro:', error);
        alert('Erro ao excluir usuário');
    }
}

function openEditModal(id, name, email, role) {
    document.getElementById('edit-user-id').value = id;
    document.getElementById('edit-name').value = name;
    document.getElementById('edit-email').value = email;
    document.getElementById('edit-role').value = role;
    document.getElementById('edit-modal').classList.remove('hidden');
}

function closeModal() {
    document.getElementById('edit-modal').classList.add('hidden');
}

document.getElementById('edit-user-form').addEventListener('submit', async (e) => {
    e.preventDefault();
    const id = document.getElementById('edit-user-id').value;
    const updateData = {
        name: document.getElementById('edit-name').value,
        email: document.getElementById('edit-email').value,
        role: document.getElementById('edit-role').value
    };

    try {
        const response = await fetch(`/api/auth/users/${id}`, {
            method: 'PUT',
            headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token}`
            },
            body: JSON.stringify(updateData)
        });

        if (response.ok) {
            alert('Usuário atualizado com sucesso!');
            closeModal();
            loadUsers();
        } else {
            const data = await response.json();
            alert(`Erro: ${data.error}`);
        }
    } catch (error) {
        console.error('Erro:', error);
        alert('Erro ao atualizar usuário');
    }
});

function logout() {
    localStorage.clear();
    window.location.href = 'index.html';
}

// Inicializar
loadUsers();
