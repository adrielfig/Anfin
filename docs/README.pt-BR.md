<div align="center">

<img src="../assets/anfin.png" width="96" alt="">

# Anfin

Música de fundo que toca quando nada mais está fazendo som e dá lugar quando algo começa.

[![Release](https://img.shields.io/github/v/release/adrielfig/Anfin?color=e0a83a)](https://github.com/adrielfig/Anfin/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (Brasil)</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/pt-BR.png" width="720" alt="A janela do Anfin: a música que está tocando e as configurações">

**[Baixar](https://github.com/adrielfig/Anfin/releases/latest)**

</div>

## Recursos

- **Só toca no silêncio.** Abra um vídeo, um jogo ou uma chamada e a música some aos poucos. Depois de alguns segundos de silêncio, ela volta suavemente, do mesmo ponto, mesmo depois de reiniciar.
- **Uma pequena janela própria.** Clique na lua para ver a capa, o título, o artista e o álbum, voltar, avançar, embaralhar, repetir uma música, ir a qualquer ponto e mudar todas as configurações. Ao fechar, a música continua.
- **Regras para cada aplicativo.** Deixe um aplicativo pausar a música, ignore só as notificações dele ou ignore-o por completo. Com as notificações do Discord ignoradas, um aviso não para a música, mas uma chamada para.
- **Respeita chamadas e tela cheia.** A música continua pausada enquanto um aplicativo usa o microfone, para não voltar em um momento de silêncio da chamada, e enquanto um jogo ou filme ocupa a tela. As duas opções podem ser desligadas, e dá para ignorar o microfone de qualquer aplicativo.
- **Funciona com aplicativos que captam áudio.** Gravadores de replay e equalizadores repetem o som do PC, e isso faz players parecidos pararem e voltarem sem fim. O Anfin os reconhece e ignora.
- **Sua própria música.** Adicione quantas pastas quiser, com as subpastas, ou uma única música para repetir sempre, e troque entre elas na janela: MP3, M4A, AAC, FLAC, WAV e WMA. A ordem aleatória toca todas as músicas uma vez antes de repetir.
- **Volume equilibrado e transição suave.** Músicas altas e baixas tocam com um volume parecido, e cada uma começa suavemente sobre o fim da anterior.
- **Escolha onde ela toca.** Siga a saída de áudio do Windows ou escolha outra, como as caixas de som enquanto você usa fones. Se ela for desconectada, a música vai para a saída do Windows até ela voltar.
- **Atalhos de teclado.** Pause com Ctrl+Alt+F9, pule a música com Ctrl+Alt+F10 e diminua ou aumente o volume com Ctrl+Alt+F11 e Ctrl+Alt+F12. Dá para escolher outras teclas nas configurações.
- **Reconhecido por outros programas.** O título, o artista, o álbum, a capa e o progresso da música aparecem nos controles de mídia do Windows e nos programas que os leem, que também podem pausar, pular e avançar. As teclas de mídia do teclado também funcionam.
- **Leve.** Um único programa pequeno, sem instalador e sem precisar de outros softwares. Ele descansa enquanto está pausado.
- **Atualiza sozinho.** O Anfin procura uma versão nova no GitHub, confere o download e a instala enquanto a música descansa. Ele só acessa a internet para isso, e você pode desligar nas configurações.
- **8 idiomas.** Inglês, alemão, espanhol, francês, português, chinês, japonês e coreano. Segue o idioma do Windows ou o que você escolher.

## Primeiros passos

1. Baixe o `Anfin.exe` da [versão mais recente](https://github.com/adrielfig/Anfin/releases/latest) e coloque-o em uma pasta só dele.
2. Abra-o. Uma lua aparece na bandeja do sistema, perto do relógio: dourada tocando, cinza em descanso.
3. Clique na lua para abrir a janela e escolha sua pasta ou uma música acima do volume, em **Adicionar pasta…** ou **Adicionar música…**. As configurações ficam na engrenagem. Com o botão direito na lua, você pausa, avança ou sai.

O `Anfin.exe` é para a maioria dos PCs, com Windows de 64 bits. Para Windows de 32 bits, use o `Anfin-x86.exe` e, para Windows em ARM, o `Anfin-arm64.exe`. Testado no Windows 10. O programa não é assinado, então o Windows pode mostrar um aviso na primeira vez.

## Configurações padrão

| Opção | Padrão |
| --- | --- |
| Pasta ou música | Sua pasta Músicas |
| Volume | 50% |
| Saída de áudio | Igual ao Windows |
| Igualar o volume das músicas | Ligado |
| Transição suave entre músicas | Ligado |
| Ordem aleatória | Ligada |
| Repetir a música | Desligado |
| Aplicativos ignorados | AutumnDeck, FxSound, HasteClip, OBS Studio |
| Pausar enquanto um aplicativo usa o microfone | Ligado, exceto HasteClip e OBS Studio |
| Pausar em tela cheia | Ligado |
| Voltar após o silêncio | Ligado, após 8 segundos |
| Atalhos de teclado | Ctrl+Alt + F9, F10, F11, F12 |
| Iniciar com o Windows | Desligado |
| Atualizar automaticamente | Ligado |
| Idioma | Igual ao Windows |

As configurações ficam em `anfin.ini`, ao lado do programa. Para remover o Anfin, desligue **Iniciar com o Windows** e apague os dois arquivos.

## Desempenho

| Estado | CPU (um núcleo) | CPU (PC inteiro) | Memória privada | Memória em uso |
| --- | ---: | ---: | ---: | ---: |
| Tocando | 1,16% | 0,29% | 11,7 MB | 26,8 MB |
| Ocioso: outro aplicativo tocando | 0,33% | 0,08% | 5,4 MB | 21,6 MB |
| Ocioso: pausado por você | 0,23% | 0,06% | 5,3 MB | 21,6 MB |
| Tocando, com a janela aberta | 1,99% | 0,50% | 22,6 MB | 52,8 MB |

Versão 1.8.0, medida por 12 segundos em cada estado em um Intel Core i5-2400 com Windows 10. A maior parte do uso de CPU ao tocar é do próprio motor de áudio do Windows. Os resultados variam com o PC e a música. Depois que a janela é aberta uma vez, cerca de 6 MB continuam em uso até o Anfin reiniciar, e procurar atualizações acrescenta cerca de 1 MB. A versão 1.10.0 usa cerca de 1 MB a mais, para os controles de mídia. Para medir no seu, use o PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Music "$HOME\Music"
```

## Compilar o código

Você precisa do [Rust](https://rustup.rs) 1.95 ou mais novo e das ferramentas de compilação C++ do Visual Studio.

```powershell
git clone https://github.com/adrielfig/Anfin.git
cd Anfin
cargo test
cargo build --release
```

O programa é criado em `target\release\anfin.exe`. Para adicionar um idioma, edite [`src/i18n.rs`](../src/i18n.rs); o compilador aponta o que faltar.

## Licença

[MIT](../LICENSE): use, modifique, compartilhe e venda livremente, mantendo o aviso de copyright.
