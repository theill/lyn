# Homebrew cask for Lyn. Publish it in a tap repository named homebrew-lyn (so people
# can run `brew install --cask theill/lyn/lyn`) once the Lyn repository and its
# releases are public; `scripts/cask.sh` rewrites version and sha256 after a release.
cask "lyn" do
  version "0.4.0"
  sha256 "b0a7c340c3b4c85ca0a198ef8253a85b64509d60f9cd7d1b4b0015db012dd2b3"

  url "https://github.com/theill/lyn/releases/download/v#{version}/Lyn-macOS.zip"
  name "Lyn"
  desc "Quiet, quick terminal"
  homepage "https://github.com/theill/lyn"

  depends_on macos: ">= :monterey"

  app "Lyn.app"

  zap trash: "~/Library/Application Support/Lyn"
end
