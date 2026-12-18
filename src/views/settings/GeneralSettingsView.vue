<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";
import {
  DEFAULT_MAX_AUTO_COLUMN_WIDTH,
  DEFAULT_PAGE_SIZE,
  DEFAULT_QUERY_ROW_LIMIT,
  useApp,
} from "../../composables/useApp";
import type { NotificationMode, PreferencesPatch } from "../../types";
import { NOTIFICATION_MODES } from "../../notifications";
import { shortcut, systemNotificationsTarget } from "../../platform";

const PAGE_SIZE_OPTIONS = [50, 100, 200, 300, 500];
const ROW_LIMIT_OPTIONS = [1000, 5000, 10_000, 50_000, 100_000];
const COLUMN_WIDTH_OPTIONS = [240, 320, 400, 480, 640, 800];
const GITHUB_URL = "https://github.com/fylzero/recon";

async function openGitHub() {
  try {
    await openUrl(GITHUB_URL);
  } catch {
    /* stay quiet if the OS cannot open the URL */
  }
}

const {
  pageSize,
  queryRowLimit,
  maxAutoColumnWidth,
  autoApplyFilters,
  notifications,
  autoCheckUpdates,
  savePreferences,
  showToast,
} = useApp();

async function save(patch: PreferencesPatch) {
  try {
    await savePreferences(patch);
  } catch (err) {
    showToast(String(err), "error");
  }
}

function selectValue(event: Event) {
  return Number((event.target as HTMLSelectElement).value);
}
</script>

<template>
  <div class="settings-pane settings-form-page">
    <div class="settings-inner">
      <div class="settings-header">
        <div>
          <div class="brand">General</div>
          <p class="muted tiny">Preferences save as you change them.</p>
        </div>
      </div>

      <section class="settings-card">
        <div class="settings-row">
          <div class="settings-row-copy">
            <h3>Rows per page</h3>
            <p class="muted tiny">
              How many rows a table tab loads at a time when you open it. Each tab can pick a
              different size, up to 500.
            </p>
          </div>
          <label class="settings-control">
            <span class="visually-hidden">Rows per page</span>
            <select :value="pageSize" @change="save({ pageSize: selectValue($event) })">
              <option v-for="size in PAGE_SIZE_OPTIONS" :key="size" :value="size">
                {{ size.toLocaleString() }}{{ size === DEFAULT_PAGE_SIZE ? " (default)" : "" }}
              </option>
              <option v-if="!PAGE_SIZE_OPTIONS.includes(pageSize)" :value="pageSize">
                {{ pageSize.toLocaleString() }}
              </option>
            </select>
          </label>
        </div>
        <div class="settings-row">
          <div class="settings-row-copy">
            <h3>Query row limit</h3>
            <p class="muted tiny">
              The most rows Recon keeps from a single query. Larger results are cut off at this
              limit.
            </p>
          </div>
          <label class="settings-control">
            <span class="visually-hidden">Query row limit</span>
            <select :value="queryRowLimit" @change="save({ queryRowLimit: selectValue($event) })">
              <option v-for="limit in ROW_LIMIT_OPTIONS" :key="limit" :value="limit">
                {{ limit.toLocaleString() }}{{ limit === DEFAULT_QUERY_ROW_LIMIT ? " (default)" : "" }}
              </option>
              <option v-if="!ROW_LIMIT_OPTIONS.includes(queryRowLimit)" :value="queryRowLimit">
                {{ queryRowLimit.toLocaleString() }}
              </option>
            </select>
          </label>
        </div>
        <div class="settings-row">
          <div class="settings-row-copy">
            <h3>Max column width</h3>
            <p class="muted tiny">
              Columns size themselves to fit their data when results load, up to this width. You
              can still drag a column wider.
            </p>
          </div>
          <label class="settings-control">
            <span class="visually-hidden">Max column width</span>
            <select
              :value="maxAutoColumnWidth"
              @change="save({ maxAutoColumnWidth: selectValue($event) })"
            >
              <option v-for="width in COLUMN_WIDTH_OPTIONS" :key="width" :value="width">
                {{ width }} px{{ width === DEFAULT_MAX_AUTO_COLUMN_WIDTH ? " (default)" : "" }}
              </option>
              <option v-if="!COLUMN_WIDTH_OPTIONS.includes(maxAutoColumnWidth)" :value="maxAutoColumnWidth">
                {{ maxAutoColumnWidth }} px
              </option>
            </select>
          </label>
        </div>
        <div class="settings-row">
          <div class="settings-row-copy">
            <h3>Apply filters automatically</h3>
            <p class="muted tiny">
              Reload the rows as you edit table filters. Turn this off for very large tables to apply
              filters only when you press Apply or {{ shortcut("⌘↵") }}.
            </p>
          </div>
          <button
            class="history-switch"
            :class="{ on: autoApplyFilters }"
            type="button"
            role="switch"
            :aria-checked="autoApplyFilters"
            @click="save({ autoApplyFilters: !autoApplyFilters })"
          >
            <span class="history-switch-track" aria-hidden="true">
              <span class="history-switch-knob" />
            </span>
            {{ autoApplyFilters ? "On" : "Off" }}
          </button>
        </div>
        <div class="settings-row">
          <div class="settings-row-copy">
            <h3>Check for updates automatically</h3>
            <p class="muted tiny">
              Looks for a new version when Recon starts and every few hours. You get a notification
              when one is ready, and Recon asks before installing it.
            </p>
          </div>
          <button
            class="history-switch"
            :class="{ on: autoCheckUpdates }"
            type="button"
            role="switch"
            :aria-checked="autoCheckUpdates"
            @click="save({ autoCheckUpdates: !autoCheckUpdates })"
          >
            <span class="history-switch-track" aria-hidden="true">
              <span class="history-switch-knob" />
            </span>
            {{ autoCheckUpdates ? "On" : "Off" }}
          </button>
        </div>
        <div class="settings-row">
          <div class="settings-row-copy">
            <h3>System notifications</h3>
            <p class="muted tiny">
              When to also send results {{ systemNotificationsTarget }}. In background only
              notifies while Recon isn't the active app.
            </p>
          </div>
          <label class="settings-control">
            <span class="visually-hidden">System notifications</span>
            <select
              :value="notifications"
              @change="
                save({
                  notifications: ($event.target as HTMLSelectElement).value as NotificationMode,
                })
              "
            >
              <option v-for="option in NOTIFICATION_MODES" :key="option.id" :value="option.id">
                {{ option.label }}
              </option>
            </select>
          </label>
        </div>
      </section>

      <section class="settings-card about-card">
        <img src="/app-icon.png" alt="Recon" class="about-mascot" />
        <div class="about-body">
          <div class="about-head">
            <div class="about-title">Recon</div>
            <button
              class="about-github"
              type="button"
              title="Open Recon on GitHub"
              aria-label="Open Recon on GitHub"
              @click="openGitHub"
            >
              <svg viewBox="0 0 16 16" aria-hidden="true">
                <path
                  d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8"
                />
              </svg>
            </button>
          </div>
          <p class="muted">
            Fast, native-feeling database client for macOS, Windows, and Linux with built-in drivers for MySQL,
            PostgreSQL, SQLite, SQL Server, Redis, and MongoDB. Part of the RazorKode tool suite alongside Shipyard,
            Dispatch, Lockshot, Conduit, and Airwave.
          </p>
          <p class="muted small-copy">MIT License · Copyright © 2026 RazorKode LLC</p>
        </div>
      </section>
    </div>
  </div>
</template>
