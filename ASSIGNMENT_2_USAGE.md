# Assignment 2 — execução e relatório

## Estruturas e medição

`MultiStartResult` associa `method` a `SearchResult`. `Single` guarda as estatísticas de uma pesquisa, a solução final e o tempo total; `Multi` guarda `MsNahchResult`. A escrita CSV trata ambas as variantes sem copiar a solução. Mantém-se o nome existente, embora `ExperimentResult` fosse mais abrangente.

`cpu-time = "1.0.0"` substitui a declaração manual de `clock()`. `ProcessTime::now()` e `.elapsed()` medem CPU do processo. `Instant` seria mais simples e sem dependências, mas mediria tempo decorrido. O tempo de CPU inclui a criação da solução inicial e todos os reinícios; exclui leitura DIMACS e exportação CSV. Tempos locais são convertidos para tempos relativos ao início da execução completa. A resolução efetiva depende do sistema; nove casas decimais no CSV não implicam precisão de nanossegundos.

## Convenções que devem ser descritas no relatório

- MAXSAT não ponderado: maximizar o número de cláusulas satisfeitas.
- Atribuição: `Vec<bool>`, com índices internos a começar em zero.
- NAHC: primeira melhoria estrita, variáveis por índice crescente, passagem reiniciada no índice zero após uma melhoria.
- VNA: vizinhanças de distância exatamente 1, 2 e 3, por essa ordem; combinações lexicográficas; volta a 1 após qualquer melhoria.
- Empates são rejeitados; movimentos rejeitados são desfeitos.
- As pesquisas param ao satisfazer todas as cláusulas ou ao esgotar as vizinhanças aplicáveis sem melhoria.
- Multistart: soluções aleatórias com probabilidade 0,5 por variável; orçamento verificado antes de cada pesquisa. O último reinício pode ultrapassar 10 milhões de avaliações.
- Cada avaliação inicial e cada candidato contam, incluindo candidatos rejeitados.
- O campo `starts` inclui a primeira pesquisa. O número de reinícios adicionais é `starts - 1`.
- Avaliações e CPU até à melhor solução registam a primeira ocorrência da melhor qualidade final, não a terminação da pesquisa.
- Cada execução usa `StdRng` com semente `base + índice`, começando em zero. Preservar Cargo.lock: não se assume estabilidade das sequências entre versões da biblioteca.

Conferir as convenções de NAHC/VNA com o pseudocódigo das aulas. Não executar variantes diferentes sob o mesmo nome sem as documentar.

## Ordem de execução e gravação

Executar os comandos na raiz do projeto. Não é necessário executar as experiências completas para compilar ou estudar o código. Os comandos abaixo são para o utilizador os lançar quando decidir recolher os resultados finais.

### 1. Validar e compilar

```sh
cargo test --locked
cargo build --release --locked
```

### 2. Criar uma pasta nova para esta recolha

```sh
results_dir="results/assignment_2_$(date +%Y%m%d_%H%M%S)"
mkdir -p "$results_dir"
rustc -Vv > "$results_dir/environment.txt"
cargo -V >> "$results_dir/environment.txt"
uname -a >> "$results_dir/environment.txt"
sysctl -n machdep.cpu.brand_string >> "$results_dir/environment.txt"
sysctl -n hw.memsize >> "$results_dir/environment.txt"
cp Cargo.toml Cargo.lock "$results_dir/"
shasum -a 256 target/release/Assigments instances/uf*.cnf > "$results_dir/checksums.txt"
```

Manter a mesma sessão de terminal: os passos seguintes usam `results_dir`. Os dois comandos `sysctl` são para macOS. Acrescentar manualmente ao registo o modo de energia, RAM em unidades legíveis e qualquer condição relevante. Guardar uma cópia do código usado, porque há ficheiros do projeto ainda não versionados.

### 3. Teste rápido de integração

```sh
for method in nahc msnahc vna msvna; do
  ./target/release/Assigments instances/uf20-01.cnf "$method" 1 42 1000 \
    > "$results_dir/smoke_${method}.csv" \
    2> "$results_dir/smoke_${method}.log"
done
```

Estes quatro ficheiros são testes, não entram nas 30 execuções finais. O orçamento reduzido só afeta os multistart.

### 4. Experiências finais: NAHC, MSNAHC, VNA e MSVNA

```sh
for method in nahc msnahc vna msvna; do
  for instance in instances/uf20-0{1,2,3}.cnf instances/uf100-0{1,2,3}.cnf instances/uf250-0{1,2,3}.cnf; do
    name="${instance##*/}"
    name="${name%.cnf}"
    ./target/release/Assigments "$instance" "$method" 30 42 10000000 \
      > "$results_dir/${method}_${name}.csv" \
      2> "$results_dir/${method}_${name}.log" || break 2
  done
done
```

O ciclo é sequencial e produz 36 CSV com 30 resultados cada (1080 execuções) se forem usadas as nove instâncias nos quatro métodos. Cada CSV completo tem 31 linhas incluindo o cabeçalho. Um ficheiro mais curto indica recolha incompleta e deve ser investigado com o respetivo log. Não confundir o orçamento com um limite de tempo: VNA e MSVNA nas maiores instâncias podem ser demorados, e uma pesquisa local não é interrompida pelo orçamento multistart. Não executar várias cópias destes ciclos em paralelo para esta recolha.

O PDF repete `uf100-02.cnf`; aqui usa-se `uf100-03.cnf` como terceira instância, já presente no projeto. O exercício 3 refere "3 instâncias" apesar da lista inicial ter nove. Este ciclo cobre todas; confirmar com o docente qual a seleção pretendida.

### 5. Ótimos locais — apenas uf20-01

```sh
./target/release/Assigments instances/uf20-01.cnf optima-exact \
  > "$results_dir/optima_exact_uf20-01.csv" \
  2> "$results_dir/optima_exact_uf20-01.log" 
./target/release/Assigments instances/uf20-01.cnf optima-up-to \
  > "$results_dir/optima_up_to_uf20-01.csv" \
  2> "$results_dir/optima_up_to_uf20-01.log"
```

Cada comando produz quatro contagens, k=1,2,3,4. São cálculos exaustivos determinísticos: não precisam de 30 repetições. O enunciado não explicita se k-bit significa exatamente k ou até k; conservar as duas tabelas permite distinguir as interpretações. Um ótimo local não tem vizinhos estritamente melhores; empates são permitidos. Para "até k", as contagens não podem aumentar com k. Essa propriedade não é exigida para "exatamente k".

## Colunas e utilização no relatório

| Coluna | Utilização |
|---|---|
| algorithm, run, seed | Identificar e reproduzir cada execução |
| best_quality | Qualidade da melhor solução dessa execução |
| evaluations_to_best | Avaliações acumuladas até à primeira ocorrência dessa qualidade |
| total_evaluations | Esforço total; pode exceder o orçamento no último reinício |
| starts | Pesquisas locais iniciadas, incluindo a primeira |
| cpu_to_best_s | Tempo de CPU acumulado até à melhor solução, em segundos |
| cpu_total_s | Tempo de CPU total da execução, em segundos |
| best_assignment | Atribuição encontrada; caráter i corresponde à variável i+1 |

A instância é identificada pelo nome do ficheiro CSV. Preservar os CSV originais. Para a melhor qualidade de uma instância/método, selecionar uma linha que atinja o máximo e usar as avaliações e CPU dessa mesma linha. Se várias linhas empatam, indicar explicitamente o critério de seleção ou apresentar as estatísticas das execuções empatadas. Não combinar os mínimos de avaliações e tempo de execuções diferentes como se fossem uma única execução.

## Todos os pontos pedidos no relatório

1. **NAHC (exercício 1):** implementar e testar vizinhança de 1 bit; 30 execuções independentes por instância; apresentar melhor qualidade, avaliações necessárias para a atingir e CPU até a atingir.
2. **MSNAHC (exercício 2):** 30 execuções independentes por instância; paragem por ótimo global ou orçamento de 10 milhões verificado no início de um reinício; mesmas três métricas.
3. **VNA (exercício 3):** vizinhanças até 3 bits; 30 execuções independentes por instância selecionada; mesmas três métricas.
4. **MSVNA (exercício 4):** 30 execuções independentes por instância; mesmos critérios de paragem multistart; mesmas três métricas.
5. **Ótimos locais (exercício 5):** estender a pesquisa exaustiva do assignment 1; apenas uf20-01; contar ótimos locais para k em {1,2,3,4}; declarar a definição de vizinhança e de ótimo local adotada.
6. **Discussão e conclusões (exercício 6):** alguns parágrafos a interpretar os resultados e apresentar conclusões.

Para contextualizar estes pontos, explicar MAXSAT/CNF/DIMACS, representação da solução, função objetivo, distância de Hamming, primeira melhoria, reinícios, mudança de vizinhança, ótimos locais/globais, empates, contagem de avaliações e medição de CPU. Estes elementos são recomendados para tornar a implementação e as experiências compreensíveis; o PDF não exige um capítulo separado para cada um.

Como análise adicional recomendada, apresentar média, mediana e desvio-padrão da qualidade nas 30 execuções e taxa de sucesso (todas as cláusulas satisfeitas). Comparar NAHC com MSNAHC, VNA com MSVNA e NAHC com VNA; discutir qualidade versus esforço, efeito do tamanho da instância e relação das contagens de ótimos locais com a pesquisa. Essas estatísticas/gráficos são complementares, não substituem as métricas explicitamente pedidas. Não inventar tempos/contagens nem tirar conclusões antes da recolha.

Tamanhos das instâncias: 20 variáveis/91 cláusulas, 100/430, 250/1065. Satisfazer todas as cláusulas certifica o ótimo global; uma qualidade inferior não prova que seja o ótimo. Documentar máquina, sistema, Rust, dependências, modo release, sementes, orçamento e convenções.

## Entrega e discussão

- Prazo do PDF: 24 de outubro de 2026, 23:59.
- ZIP com código-fonte e ficheiro com o nome exato `Report.pdf`.
- Submissão pela tutoria; submissões por email não são aceites.
- Discussão individual obrigatória: aulas de 27 ou 29 de outubro.
- O trabalho vale 25% da componente prática.

## Escolhas e alternativas de implementação

- Enum: preserva as diferenças entre pesquisa simples e multistart. Uma estrutura única com campos comuns simplificaria a exportação, mas apagaria essa distinção no tipo.
- `cpu-time`: mantém o código de medição pequeno e sem FFI manual. A alternativa sem dependência é o wrapper anterior; `Instant` mede outra grandeza.
- Combinações geradas uma a uma e movimentos feitos/desfeitos no vetor evitam criar soluções completas por candidato. Copiar cada candidato seria mais simples de isolar, com mais cópias.
- Multistart reutiliza o vetor atual e copia apenas melhores soluções. Uma alocação nova por reinício seria mais simples.
- Pesquisa exaustiva guarda 2^20 qualidades (aproximadamente 8 MiB em 64 bits) e usa máscaras XOR; reavaliar todos os vizinhos evita a cache mas repete trabalho.
- Avaliação incremental por listas de ocorrências de cada variável é uma hipótese a investigar, particularmente para 250 variáveis. Falta profiling e comparação controlada; não se afirma que a implementação atual seja ótima em desempenho.
