import { test, expect } from '@playwright/test'
import { attach } from './sandbox.ts'

/** The agent console renders this machine's agents, processes, pi tasks and restore switch. */
test('the agent console shows agents, processes and the restore service', async () => {
  const { browser, page } = await attach()
  try {
    if (await page.getByRole('dialog').count()) {
      await page.keyboard.press('Escape')
      await expect(page.getByRole('dialog')).toHaveCount(0)
    }
    await page.locator('[data-console]').click()
    await expect(page.getByRole('tablist').first()).toBeVisible()
    await expect(page.getByRole('tab').nth(0)).toBeVisible()
    await expect(page.locator('[data-agent]').first()).toBeVisible()

    await page.getByRole('tab').nth(1).click()
    await expect(page.locator('.console-filter button').nth(0)).toBeVisible()
    await expect(page.locator('.console-process').first()).toBeVisible()
    await expect(page.locator('.console-filter button').nth(1)).toBeVisible()

    await page.getByRole('tab').nth(2).click()
    await expect(page.locator('.pi-list')).toBeVisible()
    await expect(page.locator('.pi-watch')).toBeVisible()
    await expect(page.locator('.pi-counters')).toBeVisible()
    await page.locator('.pi-task', { has: page.locator('.pi-task-frac') }).first().click()
    await expect(page.locator('.pi-phases-head')).toBeVisible()
    await expect(page.locator('.pi-chips .pi-chip').first()).toBeVisible()
    await expect(page.locator('.pi-feed-head')).toBeVisible()

    await page.getByRole('tab').nth(3).click()
    await expect(page.locator('.console-card .switch').first()).toBeVisible()
    await expect(page.getByText('codync-agent-console.service')).toBeVisible()
  } finally {
    await browser.close()
  }
})
