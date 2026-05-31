pub fn calculate_bmi(weight: f64, height: f64) -> f64 {
    if height <= 0.0 {
        return 0.0;
    }
    weight / (height * height)
}

pub fn calculate_life_expectancy(age: i32, bmi: f64, smoker: bool, years_smoking: i32, exercises: bool) -> f64 {
    let mut base_expectancy;

    // Ajuste de idade: Para que a expectativa não seja menor que a idade atual + um mínimo
    if age > 60 {
        base_expectancy = (age as f64) + 20.0; // Garante um mínimo de 20 anos a mais para idosos
    } else if age > 40 {
        base_expectancy = (age as f64) + 40.0; // Garante um mínimo de 40 anos a mais para meia idade
    } else {
        base_expectancy = 80.0; // Mantém 80 para jovens como base
    }

    // Ajustes de IMC
    if bmi < 18.5 {
        base_expectancy -= 4.0; // Penalidade por baixo peso
    } else if bmi >= 18.5 && bmi <= 24.9 {
        base_expectancy += 3.0; // Bônus por peso normal
    } else if bmi > 24.9 && bmi <= 29.9 {
        base_expectancy -= 3.0; // Penalidade por sobrepeso
    } else if bmi > 29.9 && bmi <= 34.9 {
        base_expectancy -= 7.0; // Penalidade por obesidade grau I
    } else {
        base_expectancy -= 12.0; // Penalidade por obesidade severa
    }

    // Ajustes de Fumo
    if smoker {
        base_expectancy -= 8.0; // Penalidade base por ser fumante
        base_expectancy -= (years_smoking as f64) * 0.5; // Penalidade mais severa por ano fumando
    }

    // Ajustes de Exercícios
    if exercises {
        base_expectancy += 5.0; // Bônus significativo por ser ativo
    } else {
        base_expectancy -= 4.0; // Penalidade por sedentarismo
    }

    // Garante que a expectativa de vida não seja irrealmente baixa ou alta
    base_expectancy.max(age as f64 + 5.0).min(120.0)
}

pub fn get_health_recommendations(bmi: f64, smoker: bool, exercises: bool) -> Vec<String> {
    let mut recommendations = Vec::new();

    if bmi < 18.5 {
        recommendations.push("Consulte um nutricionista para um plano de ganho de peso saudável.".to_string());
        recommendations.push("Inclua alimentos ricos em nutrientes e calorias em sua dieta.".to_string());
    } else if bmi > 24.9 {
        recommendations.push("Considere uma dieta balanceada e com controle de porções.".to_string());
        recommendations.push("Aumente a ingestão de vegetais, frutas e proteínas magras.".to_string());
    }

    if smoker {
        recommendations.push("Procure ajuda profissional para parar de fumar. É a melhor decisão para sua saúde!".to_string());
        recommendations.push("Evite ambientes com fumaça e gatilhos que levem ao cigarro.".to_string());
    }

    if !exercises {
        recommendations.push("Comece com atividades físicas leves, como caminhadas de 30 minutos, 3 vezes por semana.".to_string());
        recommendations.push("Experimente exercícios que você goste, como dança, natação ou ciclismo.".to_string());
        recommendations.push("Consulte um profissional de educação física para um plano de treino adequado.".to_string());
    } else {
        recommendations.push("Mantenha sua rotina de exercícios! A consistência é chave para a saúde.".to_string());
        recommendations.push("Considere variar seus treinos para desafiar diferentes grupos musculares.".to_string());
    }

    if recommendations.is_empty() {
        recommendations.push("Parabéns! Seus hábitos de saúde estão excelentes. Continue assim!".to_string());
    }

    recommendations
}

pub fn analyze_health_trend(current_record: &crate::models::health::HealthRecord, previous_record: &crate::models::health::HealthRecord) -> Vec<String> {
    let mut trends = Vec::new();

    // Comparar IMC
    if current_record.bmi < previous_record.bmi {
        trends.push(format!("Seu IMC diminuiu de {:.2} para {:.2}. Ótimo trabalho na gestão do peso!", previous_record.bmi, current_record.bmi));
    } else if current_record.bmi > previous_record.bmi {
        trends.push(format!("Seu IMC aumentou de {:.2} para {:.2}. Fique atento à sua alimentação e atividade física.", previous_record.bmi, current_record.bmi));
    } else {
        trends.push(format!("Seu IMC se manteve em {:.2}.", current_record.bmi));
    }

    // Comparar Fumo
    if previous_record.smoker && !current_record.smoker {
        trends.push("Parabéns! Você parou de fumar, isso terá um impacto muito positivo na sua saúde.".to_string());
    } else if !previous_record.smoker && current_record.smoker {
        trends.push("Você começou a fumar. Considere os riscos e procure ajuda para parar.".to_string());
    } else if current_record.smoker && current_record.years_smoking.unwrap_or(0) > previous_record.years_smoking.unwrap_or(0) {
        trends.push(format!("Você continua fumando. Cada ano sem fumar aumenta sua expectativa de vida."));
    }

    // Comparar Exercícios
    if !previous_record.exercises && current_record.exercises {
        trends.push("Você começou a praticar exercícios! Excelente iniciativa para melhorar sua saúde.".to_string());
    } else if previous_record.exercises && !current_record.exercises {
        trends.push("Você parou de praticar exercícios. Tente retomar para manter os benefícios à saúde.".to_string());
    } else if current_record.exercises && previous_record.exercises {
        trends.push("Você continua praticando exercícios regularmente. Mantenha o bom trabalho!".to_string());
    }

    // Comparar Expectativa de Vida
    if current_record.estimated_life_expectancy > previous_record.estimated_life_expectancy {
        trends.push(format!("Sua estimativa de vida aumentou de {:.1} para {:.1} anos. Continue com os bons hábitos!", previous_record.estimated_life_expectancy, current_record.estimated_life_expectancy));
    } else if current_record.estimated_life_expectancy < previous_record.estimated_life_expectancy {
        trends.push(format!("Sua estimativa de vida diminuiu de {:.1} para {:.1} anos. Reveja seus hábitos de saúde.", previous_record.estimated_life_expectancy, current_record.estimated_life_expectancy));
    } else {
        trends.push(format!("Sua estimativa de vida se manteve em {:.1} anos.", current_record.estimated_life_expectancy));
    }

    trends
}
