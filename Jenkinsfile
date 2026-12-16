// CI for opencascade-c-bridge. Each build runs in a temporary Kubernetes pod on
// Fedora 44, the same base as tools/coverage and tools/cpp-lint.
pipeline {
  agent {
    kubernetes {
      defaultContainer 'build'
      yaml '''
spec:
  containers:
  - name: build
    image: registry.fedoraproject.org/fedora:44
    command: [sleep]
    args: [infinity]
    resources:
      requests: {cpu: "4", memory: 4Gi}
      limits: {cpu: "12", memory: 9Gi}
'''
    }
  }

  options {
    disableConcurrentBuilds()
    skipDefaultCheckout()
    timeout(time: 90, unit: 'MINUTES')
    buildDiscarder(logRotator(numToKeepStr: '20', artifactNumToKeepStr: '5'))
  }

  // Jenkins is not reachable from GitHub, so poll instead of using a webhook.
  triggers { pollSCM('H/5 * * * *') }

  environment {
    JOBS = '8'
    CARGO_BUILD_JOBS = '8'
    CARGO_TERM_COLOR = 'never'
    LD_LIBRARY_PATH = "${WORKSPACE}/build"
  }

  stages {
    stage('Checkout') {
      steps { checkout scm }
    }

    stage('Toolchain') {
      steps {
        sh '''
          dnf -y -q install --setopt=install_weak_deps=False \
            gcc-c++ cmake make git-core opencascade-devel freetype-devel \
            fontconfig-devel liberation-sans-fonts \
            rust cargo clippy rustfmt nodejs python3 python3-pip
          git config --global --add safe.directory "$WORKSPACE"
          git log -1 --oneline
          cmake --version | head -1; rustc --version; node --version; python3 --version
          rpm -q opencascade-devel
        '''
      }
    }

    stage('C library') {
      steps {
        sh '''
          cmake -S . -B build -DCMAKE_BUILD_TYPE=RelWithDebInfo
          cmake --build build -j "$JOBS"
          ctest --test-dir build --output-on-failure
        '''
      }
    }

    stage('Rust lint') {
      steps {
        sh '''
          for crate in occt-types occt-parametric-core occt-bridge occt-recipes occt-parametric; do
            cargo fmt --check --manifest-path "rust/$crate/Cargo.toml"
            cargo clippy --quiet --locked --all-targets --manifest-path "rust/$crate/Cargo.toml" -- -D warnings
          done
        '''
      }
    }

    stage('Rust tests') {
      steps {
        sh '''
          for crate in occt-types occt-parametric-core occt-bridge occt-recipes occt-parametric; do
            echo "== $crate"
            cargo test --locked --manifest-path "rust/$crate/Cargo.toml"
          done
        '''
      }
    }

    stage('Viewer tests') {
      steps {
        sh 'node --test --test-concurrency=1 rust/occt-parametric/src/bin/view/web/*.test.mjs'
      }
    }

    stage('MCP tests') {
      steps {
        sh '''
          cargo build --locked --manifest-path rust/occt-parametric/Cargo.toml --bins
          python3 -m venv /tmp/mcp-tests
          /tmp/mcp-tests/bin/pip install -q --disable-pip-version-check -r tools/model/requirements-dev.txt
          /tmp/mcp-tests/bin/python -m unittest discover -s tools/model/tests -v
        '''
      }
    }

    stage('Package') {
      steps {
        sh '''
          cmake --install build --prefix "$WORKSPACE/dist/opencascade-c-bridge"
          tar -C dist -czf "opencascade-c-bridge-$(git rev-parse --short HEAD)-fc44-x86_64.tar.gz" opencascade-c-bridge
        '''
        archiveArtifacts artifacts: 'opencascade-c-bridge-*.tar.gz', fingerprint: true
      }
    }
  }
}
