// CI for opencascade-c-bridge. Each build runs in a temporary Kubernetes pod on
// Fedora 44, the same base as tools/coverage and tools/cpp-lint.
// Secret Text token with Commit statuses: write and Contents: read on this repo.
def postToGitHub(String label, String resource, Map payload, int retries = 0) {
  withCredentials([string(credentialsId: 'opencascade-github-status', variable: 'GITHUB_STATUS_TOKEN')]) {
    withEnv(["GITHUB_RESOURCE=${resource}", "GITHUB_PAYLOAD=${groovy.json.JsonOutput.toJson(payload)}",
        "GITHUB_RETRIES=${retries}"]) {
      sh(label: label, script: '''
        set +x
        curl --fail --silent --show-error --output /dev/null \
          --connect-timeout 5 --max-time 15 --retry "$GITHUB_RETRIES" --retry-max-time 40 \
          --request POST --config - \
          --header 'Accept: application/vnd.github+json' \
          --header 'Content-Type: application/json' \
          --data "$GITHUB_PAYLOAD" \
          "https://api.github.com/repos/BenjaminGrandstaff/opencascade-c-bridge/$GITHUB_RESOURCE" <<AUTH
header = "Authorization: Bearer $GITHUB_STATUS_TOKEN"
AUTH
      ''')
    }
  }
}

def publishGitHubStatus(String state, String result) {
  catchError(buildResult: 'SUCCESS', stageResult: 'UNSTABLE', catchInterruptions: false,
      message: "Could not report Jenkins build #${env.BUILD_NUMBER} to GitHub") {
    postToGitHub('Report build status to GitHub', "statuses/${env.OPENCASCADE_CI_SHA}",
        [state: state, context: 'ci/jenkins/opencascade-c-bridge',
         description: "Jenkins build #${env.BUILD_NUMBER}: ${result}".toString()], 2)
  }
}

def publishGitHubSummary(String result) {
  catchError(buildResult: 'SUCCESS', stageResult: 'UNSTABLE', catchInterruptions: false,
      message: "Could not comment on GitHub for Jenkins build #${env.BUILD_NUMBER}") {
    String tests = sh(label: 'Summarize test results', returnStdout: true, script: '''
      for report in "C library:c" "Package smoke tests:package"; do
        file=".jenkins-report/${report#*:}.log"
        if [ -f "$file" ]; then
          awk -v suite="${report%:*}" '/[0-9]+ tests failed out of [0-9]+/ {
            printf "- %s: %d passed, %d failed\\n", suite, $NF - $(NF-5), $(NF-5)
          }' "$file"
        fi
      done
      if [ -f .jenkins-report/rust.log ]; then
        awk '/^test result: / { passed += $4; failed += $6; seen = 1 }
          END { if (seen) printf "- Rust: %d passed, %d failed\\n", passed, failed }' .jenkins-report/rust.log
      fi
      if [ -f .jenkins-report/mcp.log ]; then
        awk '/^Ran [0-9]+ tests? in / { count = $2 }
          /^OK$/ { result = "passed" }
          /^FAILED/ { result = "failed" }
          END { if (count && result) printf "- MCP: %d tests run, suite %s\\n", count, result }' .jenkins-report/mcp.log
      fi
      if [ -f .jenkins-report/publish ]; then
        cat .jenkins-report/publish
      fi
    ''').trim()
    String duration = currentBuild.durationString.replace(' and counting', '')
    String summary = "**Jenkins build #${env.BUILD_NUMBER} · ${result}** (${duration})"
    if (result != 'SUCCESS' && env.OPENCASCADE_CI_STAGE) {
      summary += "\n\nLast stage reached: ${env.OPENCASCADE_CI_STAGE}."
    }
    if (tests) {
      summary += "\n\n${tests}"
    }
    postToGitHub('Post build summary to GitHub', "commits/${env.OPENCASCADE_CI_SHA}/comments", [body: summary])
  }
}

pipeline {
  agent {
    kubernetes {
      defaultContainer 'build'
      yaml '''
spec:
  # containerd's default profile blocks io_uring before SELinux sees the
  # optional libuv requests made by CMake and CTest.
  securityContext:
    seccompProfile:
      type: RuntimeDefault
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
    PLATFORM = 'fc44-x86_64'
    // Where packages are published: the repository set up by k3s-jenkins.
    BINARIES = 'http://reposilite.maven.svc.cluster.local:8080'
    PUBLISH_PATH = 'io/github/benjamingrandstaff/opencascade-c-bridge'
    SNAPSHOTS = 'snapshots'
    RELEASES = 'releases'
  }

  stages {
    stage('Checkout') {
      steps {
        script {
          env.OPENCASCADE_CI_STAGE = env.STAGE_NAME
          env.OPENCASCADE_CI_SHA = checkout(scm).GIT_COMMIT
          sh 'mkdir -p .jenkins-report'
          publishGitHubStatus('pending', 'running')
        }
      }
    }

    stage('Toolchain') {
      steps {
        script { env.OPENCASCADE_CI_STAGE = env.STAGE_NAME }
        sh '''
          dnf -y -q install --setopt=install_weak_deps=False \
            gcc-c++ cmake make git-core opencascade-devel freetype-devel \
            fontconfig-devel liberation-sans-fonts \
            rust cargo clippy rustfmt python3 python3-pip
          git config --global --add safe.directory "$WORKSPACE"
          git log -1 --oneline
          cmake --version | head -1; rustc --version; python3 --version
          rpm -q opencascade-devel
        '''
      }
    }

    stage('C library') {
      steps {
        script { env.OPENCASCADE_CI_STAGE = env.STAGE_NAME }
        sh '''
          set -o pipefail
          cmake -S . -B build -DCMAKE_BUILD_TYPE=RelWithDebInfo -DCMAKE_INSTALL_LIBDIR=lib64
          cmake --build build -j "$JOBS"
          ctest --test-dir build --output-on-failure | tee .jenkins-report/c.log
        '''
      }
    }

    stage('Rust lint') {
      steps {
        script { env.OPENCASCADE_CI_STAGE = env.STAGE_NAME }
        sh '''
          for crate in occt-types occt-parametric-core occt-bridge occt-parametric; do
            cargo fmt --check --manifest-path "rust/$crate/Cargo.toml"
            cargo clippy --quiet --locked --all-targets --manifest-path "rust/$crate/Cargo.toml" -- -D warnings
          done
        '''
      }
    }

    stage('Rust tests') {
      steps {
        script { env.OPENCASCADE_CI_STAGE = env.STAGE_NAME }
        sh '''
          set -o pipefail
          for crate in occt-types occt-parametric-core occt-bridge occt-parametric; do
            echo "== $crate"
            cargo test --locked --manifest-path "rust/$crate/Cargo.toml" 2>&1 | tee -a .jenkins-report/rust.log
          done
        '''
      }
    }

    stage('MCP tests') {
      steps {
        script { env.OPENCASCADE_CI_STAGE = env.STAGE_NAME }
        sh '''
          set -o pipefail
          cargo build --locked --manifest-path rust/occt-parametric/Cargo.toml --bins
          python3 -m venv /tmp/mcp-tests
          /tmp/mcp-tests/bin/pip install -q --disable-pip-version-check -r tools/model/requirements-dev.txt
          /tmp/mcp-tests/bin/python -m unittest discover -s tools/model/tests -v 2>&1 | tee .jenkins-report/mcp.log
        '''
      }
    }

    stage('Package') {
      steps {
        script { env.OPENCASCADE_CI_STAGE = env.STAGE_NAME }
        sh '''
          set -o pipefail
          # Relocated CLI loads the bridge adjacent to bin/ without a build-tree path.
          cargo rustc --locked --release --manifest-path rust/occt-parametric/Cargo.toml \
            --bin occt-model --target-dir "$WORKSPACE/build/model-package" -- \
            -C strip=symbols -C 'link-arg=-Wl,-rpath,$ORIGIN/../lib64'
          prefix="$WORKSPACE/dist/opencascade-c-bridge"
          cmake --install build --prefix "$prefix"
          install -D -m 755 build/model-package/release/occt-model "$prefix/bin/occt-model"
          package="$WORKSPACE/opencascade-c-bridge-$(git rev-parse --short HEAD)-$PLATFORM.tar.gz"
          tar -C dist -czf "$package" opencascade-c-bridge

          # Use the package the way another project would.
          cmake -S tests/package -B build-package-test -DOCCT_BRIDGE_URL="$package" \
            -DOCCT_BRIDGE_SHA256="$(sha256sum "$package" | cut -d' ' -f1)"
          cmake --build build-package-test
          LD_LIBRARY_PATH= ctest --test-dir build-package-test --output-on-failure | tee .jenkins-report/package.log
        '''
        archiveArtifacts artifacts: 'opencascade-c-bridge-*.tar.gz', fingerprint: true
      }
    }

    // A commit tagged vVERSION becomes a release, which never changes. Any other commit
    // replaces the snapshot.
    stage('Publish') {
      steps {
        script { env.OPENCASCADE_CI_STAGE = env.STAGE_NAME }
        withCredentials([usernamePassword(credentialsId: 'maven-publisher',
            usernameVariable: 'PUBLISH_USERNAME', passwordVariable: 'PUBLISH_PASSWORD')]) {
          sh '''
            version=$(sed -n 's/^CMAKE_PROJECT_VERSION:STATIC=//p' build/CMakeCache.txt)
            tag=$(git tag --points-at HEAD --list 'v*')
            if [ -z "$tag" ]; then
              version="$version-SNAPSHOT"; section=$SNAPSHOTS
            elif [ "$tag" = "v$version" ]; then
              section=$RELEASES
            else
              echo "The tag is $tag, but CMakeLists.txt has version $version"; exit 1
            fi
            name="opencascade-c-bridge-$version-$PLATFORM.tar.gz"
            url="$BINARIES/$section/$PUBLISH_PATH/$version/$name"
            if [ -n "$tag" ]; then
              status=$(curl -sS -o /dev/null -w '%{http_code}' "$url")
              case $status in
                200)
                  echo "$name is already released; raise the version to publish again."
                  echo "- Package: release already published." > .jenkins-report/publish
                  exit 0 ;;
                404) ;;
                *) echo "The repository answered $status"; exit 1 ;;
              esac
            fi
            # The login goes through standard input, so it is in no command line or log.
            curl -fsS -o /dev/null -K - -H 'X-Generate-Checksums: true' \
              -T opencascade-c-bridge-*-"$PLATFORM".tar.gz "$url" <<LOGIN
user = "$PUBLISH_USERNAME:$PUBLISH_PASSWORD"
LOGIN
            echo "Published $section/$PUBLISH_PATH/$version/$name"
            printf -- '- Package: published %s.\\n' "$version" > .jenkins-report/publish
            echo "SHA256 $(sha256sum opencascade-c-bridge-*-"$PLATFORM".tar.gz | cut -d' ' -f1)"
          '''
        }
      }
    }
  }

  post {
    cleanup {
      script {
        if (env.OPENCASCADE_CI_SHA) {
          String result = currentBuild.currentResult
          String state = [SUCCESS: 'success', FAILURE: 'failure', UNSTABLE: 'failure'].get(result, 'error')
          publishGitHubStatus(state, result)
          publishGitHubSummary(result)
        }
      }
    }
  }
}
