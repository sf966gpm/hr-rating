# HR Rating

HR Rating предназначен для локального использования и формирования собственной базы рекрутеров и оценок. Приложение хранит историю взаимодействий, рассчитывает оценку каждой анкеты и общий рейтинг как среднее арифметическое.

В приложение входят реестр рекрутеров, пошаговая форма оценки и справочник критериев со штрафами. Рекрутер создаётся при сохранении первой оценки. Авторизация не требуется.

## Технологии

- Backend: Laravel for Rust.
- Frontend: Vue 3, TypeScript, Inertia.js, Tailwind CSS 4.
- База данных: PostgreSQL.

## Требования

- Rust 1.99 или новее.
- Node.js 22.18+, 24.11+ или 26+ и npm.
- PostgreSQL.

## Локальный запуск

1. Запустите PostgreSQL из `compose.yaml`:

   ```sh
   docker compose up -d postgres
   ```

   Compose создаёт базу `app`, пользователя `postgres` и публикует порт контейнера `5432` на локальный порт `5555`.

2. Создайте файл окружения:

   ```sh
   cp .env.example .env
   ```

   `.env.example` уже содержит локальные параметры подключения из `compose.yaml`.

3. Установите frontend-зависимости:

   ```sh
   npm ci
   ```

4. Создайте таблицы:

   ```sh
   laravel migrate
   ```

   Если команда `laravel` недоступна, используйте `cargo run -- migrate`.

5. Вручную заполните справочник начальными критериями:

   ```sh
   laravel db:seed criteria
   ```

   Или, если команда `laravel` недоступна:

   ```sh
   cargo run -- db:seed criteria
   ```

   Seeder автоматически не запускается при старте приложения. Он заполняет справочник только тогда, когда таблица `criteria` пуста; повторный запуск при наличии записей ничего не меняет.

6. Запустите backend, worker очереди и Vite:

   ```sh
   npm run dev
   ```

   Откройте адрес из `APP_URL` — по умолчанию `http://localhost:8000`.

## Команды разработки

```sh
npm run types:check  # Проверить типы Vue и TypeScript
npm run build        # Собрать frontend
cargo fmt            # Форматировать Rust-код
cargo check          # Проверить компиляцию Rust-кода
```

## Документация HR Rating

- [Функциональные требования](docs/features/hr-rating/requirements.feature)
- [Правила и критерии рейтинга](docs/features/hr-rating/rating.md)
- [Требования к интерфейсу](docs/features/hr-rating/frontend.md)
- [Схема базы данных](docs/features/hr-rating/database.dbml)
- [Интерактивный прототип](docs/features/hr-rating/prototype.html)
